// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-serializer.cc, src/maglev/maglev-graph-serializer.h

use std::ptr;
use crate::lib::algorithm::replace;
use crate::lib::array::array;
use crate::lib::fstream::{filebuf, ofstream};
use crate::lib::hash_table::{eq_hash_const_iterator, ne_hash_const_iterator};
use crate::lib::ios::{IosVtable, ios, ios_base};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::ostream::{OstreamVtable, ostream, print_i8, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapBasicBlockNodeBase, UnorderedMapI32DeoptFrame, UnorderedMapI32VirtualObject, UnorderedMapNodeBase, eq,
};
use crate::lib::unordered_set::{UnorderedSetDeoptFrame, UnorderedSetI32EqualTo, UnorderedSetVirtualObject};
use crate::lib::vector::VectorSharedFunctionInfoHandle;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{JSONEscaped, print_json_escaped};
use crate::src::base::strings::snprintf;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::lib::fstream::OfstreamVtable;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, New, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{
    DeoptFrame, FrameType, InlinedAllocation, NodeBase, Opcode, Phi, ValueNode, ValueRepresentation, VirtualObject,
    VirtualObjectList, opcode_to_string,
};
use crate::src::maglev::maglev_phase::{MaglevPhase, phase_name};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{HeapObject, is_string};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String, SubStringRange, SubStringRangeIterator};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_impl::print_with_os;
use crate::src::objects::union::Union;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, print_as_escaped_uc16_for_json};
use crate::src::utils::utils::print_bytecode_offset;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphAsJSON {
    pub graph: Ptr<Graph>,
}

#[inline]
pub unsafe fn as_json(graph: Ptr<Graph>) -> MaglevGraphAsJSON { MaglevGraphAsJSON { graph } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevJsonFile {
    pub vptr: Ptr<rt::Table>,
    pub __sb: filebuf,
    pub base: ios,
}

rt::derives!(MaglevJsonFile, base: ios);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevJsonFileVtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevJsonFile),
    pub delete: unsafe extern "C" fn(*mut MaglevJsonFile),
}

impl rt::Destroy for MaglevJsonFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevJsonFile) { MaglevJsonFile::destroy(&*this) }
}

unsafe extern "C" fn maglev_json_file_vtable_destroy(p0: *mut MaglevJsonFile) { (*p0).destroy() }
unsafe extern "C" fn maglev_json_file_vtable_delete(p0: *mut MaglevJsonFile) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn maglev_json_file_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)).cast::<MaglevJsonFile>().destroy()
}
unsafe extern "C" fn maglev_json_file_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)).cast::<MaglevJsonFile>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)).cast::<rt::c_void>());
}
pub static MAGLEV_JSON_FILE_VTABLE: rt::Const<(rt::VTableOf<MaglevJsonFileVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(MaglevJsonFile, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: MaglevJsonFileVtable {
                destroy: maglev_json_file_vtable_destroy,
                delete: maglev_json_file_vtable_delete,
            },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(MaglevJsonFile, base) as isize)],
            offset_to_top: -(offset_of!(MaglevJsonFile, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: maglev_json_file_vtable_destroy_2, delete: maglev_json_file_vtable_delete_2 },
        },
    ));

unsafe extern "C" fn maglev_json_file_vtt_destroy(p0: *mut ofstream) { (*p0).destroy() }
unsafe extern "C" fn maglev_json_file_vtt_delete(p0: *mut ofstream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn maglev_json_file_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<ofstream>().destroy()
}
unsafe extern "C" fn maglev_json_file_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<ofstream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<rt::c_void>());
}
unsafe extern "C" fn maglev_json_file_vtt_destroy_3(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn maglev_json_file_vtt_delete_3(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn maglev_json_file_vtt_destroy_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(176).cast::<ostream>().destroy()
}
unsafe extern "C" fn maglev_json_file_vtt_delete_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(176).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(176).cast::<rt::c_void>());
}
static MAGLEV_JSON_FILE_VTT_TABLES: rt::Const<(
    rt::VTableOf<OfstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OfstreamVtable { destroy: maglev_json_file_vtt_destroy, delete: maglev_json_file_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: ptr::null(),
        slots: IosVtable { destroy: maglev_json_file_vtt_destroy_2, delete: maglev_json_file_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable { destroy: maglev_json_file_vtt_destroy_3, delete: maglev_json_file_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: ptr::null(),
        slots: IosVtable { destroy: maglev_json_file_vtt_destroy_4, delete: maglev_json_file_vtt_delete_4 },
    },
));
pub static MAGLEV_JSON_FILE_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(MAGLEV_JSON_FILE_VTABLE)),
    Ptr::new(rt::table!(MAGLEV_JSON_FILE_VTT_TABLES)),
    Ptr::new(rt::table!(MAGLEV_JSON_FILE_VTT_TABLES, 2)),
    Ptr::new(rt::table!(MAGLEV_JSON_FILE_VTT_TABLES, 3)),
    Ptr::new(rt::table!(MAGLEV_JSON_FILE_VTT_TABLES, 1)),
    Ptr::new(rt::table!(MAGLEV_JSON_FILE_VTABLE, 1)),
]);

pub unsafe fn representation_superscript(repr: ValueRepresentation) -> Ptr<i8> {
    match repr {
        ValueRepresentation::Tagged => c"\\u1D40".p(),
        ValueRepresentation::Int32 => c"\\u1D35".p(),
        ValueRepresentation::Uint32 => c"\\u1D41".p(),
        ValueRepresentation::Float64 => c"\\u1DA0".p(),
        ValueRepresentation::HoleyFloat64 => c"\\u02B0\\u1DA0".p(),
        ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => unreachable!(),
    }
}

pub unsafe fn get_maglev_visualizer_log_file_name(
    info: Ptr<MaglevCompilationInfo>,
    optional_base_dir: Ptr<i8>,
    phase: Ptr<i8>,
    suffix: Ptr<i8>,
) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    let mut filename = array::<i8, 256> { __elems: [0; 256] };
    rt::scoped!(string, debug_name = string::new_copy(info.function_name()));
    let file_prefix: Ptr<i8> = if info.is_turbolev() {
        V8_FLAGS.trace_turbo_file_prefix.value()
    } else {
        V8_FLAGS.trace_maglev_file_prefix.value()
    };
    let optimization_id = info.optimization_id();
    if debug_name.length() > 0 {
        snprintf(
            span::from_array_mut(filename.p()),
            c"%s-%s-%i".p(),
            rt::va!(file_prefix, debug_name.c_str(), optimization_id),
        );
    } else {
        snprintf(span::from_array_mut(filename.p()), c"%s-none-%i".p(), rt::va!(file_prefix, optimization_id));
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
    if phase.is_null() {
        snprintf(
            span::from_array_mut(full_filename),
            c"%s%s.%s".p(),
            rt::va!(base_dir.data_mut(), filename.data_mut(), suffix),
        );
    } else {
        snprintf(
            span::from_array_mut(full_filename),
            c"%s%s-%s.%s".p(),
            rt::va!(base_dir.data_mut(), filename.data_mut(), phase, suffix),
        );
    }
    let buffer = rt::operator_new_array(full_filename.size_2() * size_of::<i8>()).cast::<i8>();
    rt::memcpy_inline(
        buffer.cast::<rt::c_void>(),
        full_filename.data_mut().cast::<rt::c_void>(),
        full_filename.size_2(),
    );
    UniquePtrArray::with_ptr(buffer)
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
    pub os: Ptr<ostream>,
    pub graph: Ptr<Graph>,
    pub labeller: Ptr<MaglevGraphLabeller>,
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.node_to_block.destroy_2();
        self.exception_sources.destroy();
        self.printed_virtual_objects.destroy();
        self.printed_deopt_frames.destroy();
        self.virtual_object_ids.destroy_2();
        self.deopt_frame_ids.destroy_2();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualIdAssigner {
    pub writer: Ptr<JSONMaglevGraphWriter>,
}

impl VirtualIdAssigner {
    #[inline]
    pub unsafe fn new(writer: Ptr<JSONMaglevGraphWriter>) -> Self { Self { writer } }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        *self.writer.node_to_block.index_copy_2(node.p()).m() = state.block();
        self.writer.register_deopt_info(node);
        self.writer.register_exception_info(node, state.block());
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePrinter {
    pub writer: Ptr<JSONMaglevGraphWriter>,
    pub first: bool,
}

impl NodePrinter {
    #[inline]
    pub unsafe fn new(writer: Ptr<JSONMaglevGraphWriter>) -> Self { Self { writer, first: true } }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.writer.print_node_and_dependencies(node, state.block(), self.first.p());
        ProcessResult::Continue
    }
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn construct(&self, os: Ptr<ostream>, graph: Ptr<Graph>) {
        self.m().deopt_frame_ids = UnorderedMapI32DeoptFrame::new();
        self.m().virtual_object_ids = UnorderedMapI32VirtualObject::new();
        self.m().printed_deopt_frames = UnorderedSetDeoptFrame::new();
        self.m().printed_virtual_objects = UnorderedSetVirtualObject::new();
        self.m().exception_sources = UnorderedMapNodeBase::new();
        self.m().node_to_block = UnorderedMapBasicBlockNodeBase::new();
        self.m().next_virtual_id = 0;
        self.m().os = os;
        self.m().graph = graph;
        self.m().labeller = graph.graph_labeller();
        rt::dcheck!(!self.labeller.is_null());
    }

    #[inline]
    pub unsafe fn print(&self) {
        self.initialize_virtual_node_ids();
        print_str(self.os, c"{\n\"nodes\":[".p());
        self.print_nodes();
        print_str(self.os, c"\n],\n\"edges\":[".p());
        self.print_edges();
        print_str(self.os, c"\n],\n\"blocks\":[".p());
        self.print_blocks();
        print_str(self.os, c"\n]}".p());
    }

    #[inline]
    pub unsafe fn print_deopt_frame_and_dependencies(
        &self,
        frame: Ptr<DeoptFrame>,
        block: Ptr<BasicBlock>,
        first: Ptr<bool>,
    ) {
        if frame.is_null() {
            return;
        }
        if ne_hash_const_iterator(self.printed_deopt_frames.find_mut(frame.p()), self.printed_deopt_frames.end_mut()) {
            return;
        }
        if !frame.parent().is_null() {
            self.print_deopt_frame_and_dependencies(frame.parent(), block, first);
        }
        let vos = frame.get_virtual_objects();
        let begin = vos.begin();
        let end = vos.end();
        while begin.ne(end) {
            let vo = *begin.deref();
            self.print_virtual_object_and_dependencies(vo, block, first);
            begin.inc();
        }
        let id = *self.deopt_frame_ids.index_copy_2(frame.p());
        self.print_deopt_frame_node(frame, id, block, first);
        self.printed_deopt_frames.insert_copy(frame.p());
    }

    #[inline]
    pub unsafe fn print_virtual_object_and_dependencies(
        &self,
        vo: Ptr<VirtualObject>,
        block: Ptr<BasicBlock>,
        first: Ptr<bool>,
    ) {
        if vo.is_null() {
            return;
        }
        if ne_hash_const_iterator(self.printed_virtual_objects.find_mut(vo.p()), self.printed_virtual_objects.end_mut())
        {
            return;
        }
        let mut i: i32 = 0;
        while i < vo.slot_count() {
            let val = vo.get_by_index(i as u32);
            if !val.is_null() && val.is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>() {
                self.print_virtual_object_and_dependencies((*val).cast_mut::<VirtualObject>(), block, first);
            }
            i += 1;
        }
        let id = *self.virtual_object_ids.index_copy_2(vo.p());
        self.print_virtual_object_node(vo, id, block, first);
        self.printed_virtual_objects.insert_copy(vo.p());
    }

    #[inline]
    pub unsafe fn print_node_and_dependencies(&self, node: Ptr<NodeBase>, block: Ptr<BasicBlock>, first: Ptr<bool>) {
        if node.properties().has_eager_deopt_info() {
            self.print_deopt_frame_and_dependencies(node.eager_deopt_info().top_frame(), block, first);
        }
        if node.properties().can_lazy_deopt() {
            self.print_deopt_frame_and_dependencies(node.lazy_deopt_info().top_frame(), block, first);
        }
        self.print_node(node, block, first);
    }

    #[inline]
    pub unsafe fn print_nodes(&self) {
        let printer = GraphProcessor::<NodePrinter>::new(self.p());
        printer.process_graph(self.graph);
    }

    #[inline]
    pub unsafe fn print_node(&self, node: Ptr<NodeBase>, block: Ptr<BasicBlock>, first: Ptr<bool>) {
        if !*first {
            print_str(self.os, c",\n".p());
        }
        *first.m() = false;
        let id = self.labeller.node_id(node);
        print_str(print_str(self.os, c"{\"id\":".p()).shl_i32(id), c",".p());
        if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
            let phi = (*node).cast::<Phi>();
            print_str(
                print_str(self.os, c"\"title\":\"Phi".p()),
                representation_superscript(phi.cast::<ValueNode>().value_representation()),
            );
            if phi.is_exception_phi() {
                print_str(self.os, c"\\u2091".p());
            }
            print_str(self.os, c"\",".p());
        } else {
            print_str(print_str(print_str(self.os, c"\"title\":\"".p()), opcode_to_string(node.opcode())), c"\",".p());
        }
        if !block.is_null() {
            print_str(print_str(self.os, c"\"block_id\":".p()).shl_u32(block.id()), c",".p());
        } else {
            print_str(self.os, c"\"block_id\":0,".p());
        }
        if node.is_control_node() || node.properties().can_throw() {
            print_str(self.os, c"\"control\":true,".p());
        }
        print_str(self.os, c"\"op_effects\":\"\"".p());
        if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
            let phi = (*node).cast::<Phi>();
            let a = print_str(self.os, c", \"properties\":\"Owner: ".p());
            rt::object!(string, t = phi.owner().to_string());
            print_str(print_string(a, t), c"\"".p());
        }
        let provenance = self.labeller.get_node_provenance(node);
        if provenance.position.is_known() {
            print_str(
                print_str(
                    print_str(self.os, c", \"sourcePosition\":{\"scriptOffset\":".p())
                        .shl_i32(provenance.position.script_offset()),
                    c",\"inliningId\":".p(),
                )
                .shl_i32(provenance.position.inlining_id()),
                c"}".p(),
            );
        }
        print_str(self.os, c"}".p());
    }

    #[inline]
    pub unsafe fn print_edges(&self) {
        let mut first = true;
        for block in rt::values(self.graph.begin(), self.graph.end()) {
            if block.is_dead() {
                continue;
            }
            if block.has_phi() {
                let range = block.phis();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while !begin.eq(end) {
                    let phi = *begin.deref();
                    self.print_edges_for_node(phi.base.base.p(), block, first.p());
                    begin.inc();
                }
            }
            let range = block.nodes();
            for at_3 in rt::each(range.begin_mut(), range.end_mut()) {
                let node = *at_3;
                if node.is_null() {
                    continue;
                }
                self.print_edges_for_node(node.cast(), block, first.p());
            }
            if !block.control_node().is_null() {
                self.print_edges_for_node(block.control_node().cast(), block, first.p());
            }
        }
        let begin = self.deopt_frame_ids.begin_mut();
        let end = self.deopt_frame_ids.end_mut();
        while !eq(begin, end) {
            let parts = begin.deref();
            let frame = parts.first.p();
            let id = parts.second.p();
            self.print_edges_for_deopt_frame(*frame, *id, first.p());
            begin.inc();
        }
        let begin_2 = self.virtual_object_ids.begin_mut();
        let end_2 = self.virtual_object_ids.end_mut();
        while !eq(begin_2, end_2) {
            let parts = begin_2.deref();
            let vo = parts.first.p();
            let id = parts.second.p();
            self.print_edges_for_virtual_object(*vo, *id, first.p());
            begin_2.inc();
        }
    }

    #[inline]
    pub unsafe fn print_edges_for_node(&self, node: Ptr<NodeBase>, block: Ptr<BasicBlock>, first: Ptr<bool>) {
        let target_id = self.labeller.node_id(node);
        let mut i: i32 = 0;
        while i < node.input_count() {
            let input = node.input_node(i);
            let source_id = self.labeller.node_id(input.base.base.p());
            if !*first {
                print_str(self.os, c",\n".p());
            }
            *first.m() = false;
            print_str(print_str(self.os, c"{\"source\":".p()).shl_i32(source_id), c",".p());
            print_str(print_str(self.os, c"\"target\":".p()).shl_i32(target_id), c",".p());
            print_str(self.os, c"\"type\":\"value\"}".p());
            i += 1;
        }
        if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
            let phi = (*node).cast::<Phi>();
            if phi.is_exception_phi() {
                let it = self.exception_sources.find_mut_3(block.p());
                if !eq(it, self.exception_sources.end_mut()) {
                    rt::scoped!(UnorderedSetI32EqualTo, printed_sources = UnorderedSetI32EqualTo::new());
                    let range = it.second.p();
                    for source in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        let mut value_source: Ptr<NodeBase> = Ptr::null();
                        if phi.owner().eq(Register::virtual_accumulator()) {
                            if matches!(source.opcode(), Opcode::Throw) {
                                value_source = source.input_node(0).base.base.p();
                            } else {
                                value_source = source;
                            }
                        } else if source.properties().can_lazy_deopt() {
                            let handler_info = source.exception_handler_info();
                            let non_const_source = source;
                            let lazy_frame =
                                non_const_source.lazy_deopt_info_mut().get_frame_for_exception_handler(handler_info);
                            value_source =
                                lazy_frame.frame_state().get_value_of(phi.owner(), lazy_frame.unit()).base.base.p();
                        }
                        if !value_source.is_null() {
                            let source_id = self.labeller.node_id(value_source);
                            if source_id >= 0
                                && eq_hash_const_iterator(
                                    printed_sources.find_mut(source_id.p()),
                                    printed_sources.end_mut(),
                                )
                            {
                                self.print_virtual_edge(source_id, target_id, c"value".p(), first);
                                printed_sources.insert_copy(source_id.p());
                            }
                        }
                    }
                }
            }
        }
        if node.properties().has_eager_deopt_info() {
            let frame_id = *self.deopt_frame_ids.index_move_2(Ptr::to(&mut node.eager_deopt_info().top_frame()));
            self.print_virtual_edge(frame_id, target_id, c"frame-state".p(), first);
        }
        if node.properties().can_lazy_deopt() {
            let frame_id = *self.deopt_frame_ids.index_move_2(Ptr::to(&mut node.lazy_deopt_info().top_frame()));
            self.print_virtual_edge(frame_id, target_id, c"frame-state".p(), first);
        }
        if node.properties().can_throw() {
            let info = node.exception_handler_info();
            if info.has_exception_handler() && !info.should_lazy_deopt() {
                let catch_block = info.catch_block();
                if !catch_block.is_null() {
                    let catch_target_id = self.labeller.node_id(catch_block.control_node().cast());
                    self.print_virtual_edge(target_id, catch_target_id, c"control".p(), first);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn print_blocks(&self) {
        let mut first = true;
        for block in rt::values(self.graph.begin(), self.graph.end()) {
            if block.is_dead() {
                continue;
            }
            if !first {
                print_str(self.os, c",\n".p());
            }
            first = false;
            print_str(print_str(self.os, c"{\"id\":".p()).shl_u32(block.id()), c",".p());
            let mut type_ = c"BLOCK".p();
            if block.is_loop() {
                type_ = c"LOOP".p();
            } else if block.is_merge_block() {
                type_ = c"MERGE".p();
            }
            print_str(print_str(print_str(self.os, c"\"type\":\"".p()), type_), c"\",".p());
            print_str(
                print_str(
                    print_str(self.os, c"\"exception\":".p()),
                    if block.is_exception_handler_block() { c"true".p() } else { c"false".p() },
                ),
                c",".p(),
            );
            print_str(
                print_str(
                    print_str(self.os, c"\"deferred\":".p()),
                    if block.is_deferred() { c"true".p() } else { c"false".p() },
                ),
                c",".p(),
            );
            print_str(self.os, c"\"predecessors\":[".p());
            let mut first_pred = true;
            block.for_each_predecessor({
                let first_pred = first_pred.p();
                move |pred: Ptr<BasicBlock>| {
                    if !*first_pred {
                        print_str(self.os, c", ".p());
                    }
                    *first_pred.m() = false;
                    self.os.shl_u32(pred.id());
                }
            });
            if block.is_exception_handler_block() {
                let it = self.exception_sources.find_mut_3(block.p());
                if !eq(it, self.exception_sources.end_mut()) {
                    rt::scoped!(UnorderedSetI32EqualTo, pred_ids = UnorderedSetI32EqualTo::new());
                    let range = it.second.p();
                    for source in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        let block_it = self.node_to_block.find_mut_2(source.p());
                        if !eq(block_it, self.node_to_block.end_mut()) {
                            pred_ids.insert(Ptr::to(&mut (block_it.second.id() as i32)));
                        }
                    }
                    let begin = pred_ids.begin_mut();
                    let end = pred_ids.end_mut();
                    while ne_hash_const_iterator(begin, end) {
                        let pred_id = *begin.deref();
                        if !first_pred {
                            print_str(self.os, c", ".p());
                        }
                        first_pred = false;
                        self.os.shl_i32(pred_id);
                        begin.inc();
                    }
                }
            }
            print_str(self.os, c"]}".p());
        }
    }

    #[inline]
    pub unsafe fn initialize_virtual_node_ids(&self) {
        self.m().next_virtual_id = self.labeller.max_node_id().wrapping_add(1);
        let assigner = GraphProcessor::<VirtualIdAssigner>::new(self.p());
        assigner.process_graph(self.graph);
    }

    #[inline]
    pub unsafe fn register_exception_info(&self, node: Ptr<NodeBase>, block: Ptr<BasicBlock>) {
        if node.properties().can_throw() {
            let info = node.exception_handler_info();
            if info.has_exception_handler() && !info.should_lazy_deopt() {
                let catch_block = info.catch_block();
                if !catch_block.is_null() {
                    self.exception_sources.index_copy(catch_block.p()).push_back_copy(node);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn register_deopt_info(&self, node: Ptr<NodeBase>) {
        if node.properties().has_eager_deopt_info() {
            self.register_deopt_frame(node.eager_deopt_info().top_frame());
        }
        if node.properties().can_lazy_deopt() {
            self.register_deopt_frame(node.lazy_deopt_info().top_frame());
        }
    }

    #[inline]
    pub unsafe fn register_deopt_frame(&self, frame: Ptr<DeoptFrame>) {
        if frame.is_null() {
            return;
        }
        if !eq(self.deopt_frame_ids.find_mut_2(frame.p()), self.deopt_frame_ids.end_mut()) {
            return;
        }
        let v = self.next_virtual_id;
        self.m().next_virtual_id = v.wrapping_add(1);
        *self.deopt_frame_ids.index_copy_2(frame.p()).m() = v;
        let vos = frame.get_virtual_objects();
        let begin = vos.begin();
        let end = vos.end();
        while begin.ne(end) {
            let vo = *begin.deref();
            self.register_virtual_object(vo);
            begin.inc();
        }
        if !frame.parent().is_null() {
            self.register_deopt_frame(frame.parent());
        }
    }

    #[inline]
    pub unsafe fn register_virtual_object(&self, vo: Ptr<VirtualObject>) {
        if vo.is_null() {
            return;
        }
        if !eq(self.virtual_object_ids.find_mut_2(vo.p()), self.virtual_object_ids.end_mut()) {
            return;
        }
        let v = self.next_virtual_id;
        self.m().next_virtual_id = v.wrapping_add(1);
        *self.virtual_object_ids.index_copy_2(vo.p()).m() = v;
        let mut i: i32 = 0;
        while i < vo.slot_count() {
            let val = vo.get_by_index(i as u32);
            if !val.is_null() && val.is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>() {
                self.register_virtual_object((*val).cast_mut::<VirtualObject>());
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_value_node_id(&self, mut val: Ptr<ValueNode>, vos: Ptr<VirtualObjectList>) -> i32 {
        val = val.unwrap_identities();
        if val.is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>() {
            let it = self.virtual_object_ids.find_mut_2(Ptr::to(&mut (*val).cast::<VirtualObject>()));
            // DCHECK(it != virtual_object_ids.end());
            return it.second;
        }
        if matches!(val.opcode(), Opcode::InlinedAllocation) && !vos.is_empty() {
            let alloc_ = (*val).cast::<InlinedAllocation>();
            if alloc_.has_been_analysed() && alloc_.has_been_elided() {
                let vo = vos.find_allocated_with(alloc_);
                if !vo.is_null() {
                    let it = self.virtual_object_ids.find_mut_2(vo.p());
                    // DCHECK(it != virtual_object_ids.end());
                    return it.second;
                }
            }
        }
        self.labeller.node_id(val.base.base.p())
    }

    #[inline]
    pub unsafe fn print_deopt_frame_node(
        &self,
        frame: Ptr<DeoptFrame>,
        id: i32,
        block: Ptr<BasicBlock>,
        first: Ptr<bool>,
    ) {
        if !*first {
            print_str(self.os, c",\n".p());
        }
        *first.m() = false;
        print_str(print_str(self.os, c"{\"id\":".p()).shl_i32(id), c",".p());
        print_str(
            print_str(print_str(self.os, c"\"title\":\"*".p()), self.frame_type_to_string(frame.type_())),
            c"\",".p(),
        );
        print_str(print_str(self.os, c"\"block_id\":".p()).shl_u32(block.id()), c",".p());
        print_str(self.os, c"\"op_effects\":\"\",".p());
        print_str(self.os, c"\"properties\":\"".p());
        print_str(print_str(print_str(self.os, c"Type: ".p()), self.frame_type_to_string(frame.type_())), c"\\n".p());
        if matches!(frame.type_(), FrameType::InterpretedFrame) {
            print_str(
                print_bytecode_offset(
                    print_str(self.os, c"Bytecode offset: ".p()),
                    frame.as_interpreted().bytecode_position(),
                ),
                c"\\n".p(),
            );
        }
        print_str(
            print_str(
                print_str(self.os, c"Func: ".p()),
                rt::scoped(frame.get_shared_function_info().object().debug_name_c_str()).0.get(),
            ),
            c"\\n".p(),
        );
        print_str(self.os, c"\"".p());
        let pos = frame.get_source_position();
        if pos.is_known() {
            print_str(
                print_str(
                    print_str(self.os, c", \"sourcePosition\":{\"scriptOffset\":".p()).shl_i32(pos.script_offset()),
                    c",\"inliningId\":".p(),
                )
                .shl_i32(pos.inlining_id()),
                c"}".p(),
            );
        }
        print_str(self.os, c"}".p());
    }

    #[inline]
    pub unsafe fn frame_type_to_string(&self, type_: FrameType) -> Ptr<i8> {
        match type_ {
            FrameType::InterpretedFrame => c"FrameState".p(),
            FrameType::InlinedArgumentsFrame => c"InlinedArgumentsFrame".p(),
            FrameType::ConstructInvokeStubFrame => c"ConstructInvokeStubFrame".p(),
            FrameType::BuiltinContinuationFrame => c"BuiltinContinuationFrame".p(),
        }
    }

    #[inline]
    pub unsafe fn print_virtual_object_node(
        &self,
        vo: Ptr<VirtualObject>,
        id: i32,
        block: Ptr<BasicBlock>,
        first: Ptr<bool>,
    ) {
        if !*first {
            print_str(self.os, c",\n".p());
        }
        *first.m() = false;
        print_str(print_str(self.os, c"{\"id\":".p()).shl_i32(id), c",".p());
        print_str(print_str(self.os, c"\"title\":\"*VirtualObject[#".p()).shl_u32(vo.id()), c"]\",".p());
        print_str(print_str(self.os, c"\"block_id\":".p()).shl_u32(block.id()), c",".p());
        print_str(self.os, c"\"op_effects\":\"\",".p());
        print_str(self.os, c"\"properties\":\"".p());
        print_str(print_str(self.os, c"Slots: ".p()).shl_i32(vo.slot_count()), c"\\n".p());
        let mut i: i32 = 0;
        while i < vo.slot_count() {
            let val = vo.get_by_index(i as u32);
            print_str(print_str(self.os, c"  slot ".p()).shl_i32(i), c": ".p());
            if !val.is_null() {
                if val.is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>() {
                    print_str(
                        print_str(self.os, c"VirtualObject[#".p()).shl_u32((*val).cast_mut::<VirtualObject>().id()),
                        c"]".p(),
                    );
                } else {
                    print_str(print_str(self.os, opcode_to_string(val.opcode())), c"n".p())
                        .shl_i32(self.labeller.node_id(val.base.base.p()));
                }
            } else {
                print_str(self.os, c"empty".p());
            }
            print_str(self.os, c"\\n".p());
            i += 1;
        }
        print_str(self.os, c"\"".p());
        print_str(self.os, c"}".p());
    }

    #[inline]
    pub unsafe fn print_virtual_edge(&self, source_id: i32, target_id: i32, type_: Ptr<i8>, first: Ptr<bool>) {
        if !*first {
            print_str(self.os, c",\n".p());
        }
        *first.m() = false;
        print_str(print_str(self.os, c"{\"source\":".p()).shl_i32(source_id), c",".p());
        print_str(print_str(self.os, c"\"target\":".p()).shl_i32(target_id), c",".p());
        print_str(print_str(print_str(self.os, c"\"type\":\"".p()), type_), c"\"}".p());
    }

    #[inline]
    pub unsafe fn print_edges_for_deopt_frame(&self, frame: Ptr<DeoptFrame>, id: i32, first: Ptr<bool>) {
        if !frame.parent().is_null() {
            let parent_id = *self.deopt_frame_ids.index_move_2(Ptr::to(&mut frame.parent()));
            self.print_virtual_edge(parent_id, id, c"frame-state".p(), first);
        }
        let mut vos = frame.get_virtual_objects();
        if matches!(frame.type_(), FrameType::InterpretedFrame) {
            let state = frame.as_interpreted().frame_state();
            let unit = frame.as_interpreted().unit();
            state.for_each_parameter(unit, {
                let vos = vos.p();
                move |val: Ptr<ValueNode>, reg: Register| {
                    if !val.is_null() {
                        let val_id = self.get_value_node_id(val, vos);
                        self.print_virtual_edge(val_id, id, c"frame-state".p(), first);
                    }
                }
            });
            state.for_each_local(unit, {
                let vos = vos.p();
                move |val: Ptr<ValueNode>, reg: Register| {
                    if !val.is_null() {
                        let val_id = self.get_value_node_id(val, vos);
                        self.print_virtual_edge(val_id, id, c"frame-state".p(), first);
                    }
                }
            });
            if state.liveness().accumulator_is_live() {
                let val = *state.accumulator(unit);
                if !val.is_null() {
                    let val_id = self.get_value_node_id(val, vos.p());
                    self.print_virtual_edge(val_id, id, c"frame-state".p(), first);
                }
            }
            let closure = frame.as_interpreted().closure();
            if !closure.is_null() {
                let closure_id = self.get_value_node_id(closure, vos.p());
                self.print_virtual_edge(closure_id, id, c"frame-state".p(), first);
            }
        } else if matches!(frame.type_(), FrameType::InlinedArgumentsFrame) {
            let closure = frame.as_inlined_arguments().closure();
            if !closure.is_null() {
                let closure_id = self.get_value_node_id(closure, vos.p());
                self.print_virtual_edge(closure_id, id, c"frame-state".p(), first);
            }
            let range = frame.as_inlined_arguments().arguments();
            for val in rt::values(range.begin(), range.end()) {
                if !val.is_null() {
                    let val_id = self.get_value_node_id(val, vos.p());
                    self.print_virtual_edge(val_id, id, c"frame-state".p(), first);
                }
            }
        } else if matches!(frame.type_(), FrameType::ConstructInvokeStubFrame) {
            let receiver = frame.as_construct_stub().receiver();
            if !receiver.is_null() {
                let receiver_id = self.get_value_node_id(receiver, vos.p());
                self.print_virtual_edge(receiver_id, id, c"frame-state".p(), first);
            }
            let context = frame.as_construct_stub().context();
            if !context.is_null() {
                let context_id = self.get_value_node_id(context, vos.p());
                self.print_virtual_edge(context_id, id, c"frame-state".p(), first);
            }
        } else if matches!(frame.type_(), FrameType::BuiltinContinuationFrame) {
            let range = frame.as_builtin_continuation().parameters();
            for val in rt::values(range.begin(), range.end()) {
                if !val.is_null() {
                    let val_id = self.get_value_node_id(val, vos.p());
                    self.print_virtual_edge(val_id, id, c"frame-state".p(), first);
                }
            }
            let context = frame.as_builtin_continuation().context();
            if !context.is_null() {
                let context_id = self.get_value_node_id(context, vos.p());
                self.print_virtual_edge(context_id, id, c"frame-state".p(), first);
            }
        }
    }

    #[inline]
    pub unsafe fn print_edges_for_virtual_object(&self, vo: Ptr<VirtualObject>, id: i32, first: Ptr<bool>) {
        let mut i: i32 = 0;
        while i < vo.slot_count() {
            let val = vo.get_by_index(i as u32);
            if !val.is_null() {
                let val_id = self.get_value_node_id(val, Ptr::to(&mut VirtualObjectList::new()));
                self.print_virtual_edge(val_id, id, c"frame-state".p(), first);
            }
            i += 1;
        }
    }
}

impl rt::Destroy for JSONMaglevGraphWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSONMaglevGraphWriter) { JSONMaglevGraphWriter::destroy(&*this) }
}

rt::forward!(VirtualIdAssigner as New<JSONMaglevGraphWriter>: new(writer: Ptr<JSONMaglevGraphWriter>) -> Self = Self::new);
rt::forward!(NodePrinter as New<JSONMaglevGraphWriter>: new(writer: Ptr<JSONMaglevGraphWriter>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceIdAssigner {
    pub printed: VectorSharedFunctionInfoHandle,
}

impl SourceIdAssigner {
    #[inline]
    pub unsafe fn destroy(&self) { self.printed.destroy(); }

    #[inline]
    pub unsafe fn new(reserve: usize) -> Self {
        let this = Self { printed: VectorSharedFunctionInfoHandle::new() };
        this.printed.reserve(reserve);
        this
    }

    #[inline]
    pub unsafe fn get_id_for(&self, shared: Handle_2<SharedFunctionInfo>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < self.printed.size() {
            if self.printed.at_mut(i as usize).base.is_identical_to_handle_base(shared.base) {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        let source_id = self.printed.size() as i32;
        self.printed.push_back_copy(shared);
        source_id
    }
}

impl rt::Destroy for SourceIdAssigner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceIdAssigner) { SourceIdAssigner::destroy(&*this) }
}

pub unsafe fn json_print_all_source_with_positions(
    os: Ptr<ostream>,
    info: Ptr<MaglevCompilationInfo>,
    graph: Ptr<Graph>,
    isolate: Ptr<Isolate>,
) {
    print_str(os, c"\"sources\" : {".p());
    let shared_info = info.toplevel_compilation_unit().shared_function_info().object();
    let script: DirectHandle<Script> =
        if shared_info.base.is_null() || shared_info.script().base.eq(TaggedObject::new().base) {
            <DirectHandle<Script>>::new()
        } else {
            direct_handle_tagged::<Script, _, Handle_2<Script>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
                isolate,
            )
        };
    json_print_function_source(
        os,
        -1,
        info.function_name(),
        script,
        isolate,
        DirectHandle::from_handle(shared_info),
        true,
    );
    let inlined = graph.inlined_functions();
    rt::scoped!(SourceIdAssigner, id_assigner = SourceIdAssigner::new(graph.inlined_functions().size()));
    let mut id: u32 = 0;
    while (id as usize) < inlined.size() {
        print_str(os, c", ".p());
        let shared = inlined.index(id as usize).shared_info;
        let source_id = id_assigner.get_id_for(shared);
        json_print_function_source(
            os,
            source_id,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    rt::scoped(shared.debug_name_c_str()).0.get(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            direct_handle_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()), isolate),
            isolate,
            DirectHandle::from_handle(shared),
            true,
        );
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".p());
}

pub unsafe fn json_print_bytecode_source(
    os: Ptr<ostream>,
    source_id: i32,
    function_name: Ptr<string>,
    bytecode_array: DirectHandle<BytecodeArray>,
    feedback_vector: Tagged<FeedbackVector>,
) {
    print_str(print_str(os, c"\"".p()).shl_i32(source_id), c"\" : {".p());
    print_str(os, c"\"sourceId\": ".p()).shl_i32(source_id);
    print_str(print_string(print_str(os, c", \"functionName\": \"".p()), function_name), c"\"".p());
    print_str(os, c", \"bytecodeSource\": ".p());
    bytecode_array.print_json(os);
    print_str(os, c", \"feedbackVector\": \"".p());
    if !feedback_vector.base.is_null() {
        rt::object!(stream = stringstream::construct());
        print_with_os(feedback_vector.base.base, stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        rt::object!(string, mut s = stream.str());
        for c in rt::values(s.begin_mut().__i, s.end_mut().__i) {
            if c as u8 == b'\n' {
                print_str(os, c"\\n".p());
            } else if c as u8 == b'"' {
                print_str(os, c"\\\"".p());
            } else if c == 92 {
                print_str(os, c"\\\\".p());
            } else {
                print_i8(os, c);
            }
        }
    }
    print_str(os, c"\"}".p());
}

pub unsafe fn json_print_all_bytecode_sources(
    os: Ptr<ostream>,
    info: Ptr<MaglevCompilationInfo>,
    graph: Ptr<Graph>,
    isolate: Ptr<Isolate>,
) {
    print_str(os, c"\"bytecodeSources\" : {".p());
    let bytecode_array =
        <DirectHandle<BytecodeArray>>::from_handle(info.toplevel_compilation_unit().bytecode().object());
    let feedback_vector = info.toplevel_function().feedback_vector();
    json_print_bytecode_source(os, -1, info.function_name(), bytecode_array, feedback_vector);
    let inlined = graph.inlined_functions();
    rt::scoped!(SourceIdAssigner, id_assigner = SourceIdAssigner::new(graph.inlined_functions().size()));
    let mut id: u32 = 0;
    while (id as usize) < inlined.size() {
        let shared = inlined.index(id as usize).shared_info;
        print_str(os, c", ".p());
        let source_id = id_assigner.get_id_for(shared);
        json_print_bytecode_source(
            os,
            source_id,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    rt::scoped(shared.debug_name_c_str()).0.get(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            DirectHandle::from_handle(inlined.index(id as usize).bytecode_array),
            Tagged::new(),
        );
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".p());
}

pub unsafe fn json_print_function_source(
    os: Ptr<ostream>,
    source_id: i32,
    function_name: Ptr<string>,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
    shared: DirectHandle<SharedFunctionInfo>,
    with_key: bool,
) {
    if with_key {
        print_str(print_str(os, c"\"".p()).shl_i32(source_id), c"\" : ".p());
    }
    print_str(os, c"{ ".p());
    print_str(os, c"\"sourceId\": ".p()).shl_i32(source_id);
    print_str(print_string(print_str(os, c", \"functionName\": \"".p()), function_name), c"\" ".p());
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

impl MaglevJsonFile {
    pub unsafe fn construct(&self, info: Ptr<MaglevCompilationInfo>, mode: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(MAGLEV_JSON_FILE_VTT.p().cast(), info, mode);
    }

    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, info: Ptr<MaglevCompilationInfo>, mode: u32) {
        self.p().cast::<ofstream>().construct_base_with_c_str(
            vtt.add(1),
            rt::scoped(get_maglev_visualizer_log_file_name(
                info,
                V8_FLAGS.trace_turbo_path.to_value(),
                Ptr::null(),
                c"json".p(),
            ))
            .0
            .get(),
            mode,
        );
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
    }

    pub unsafe fn destroy(&self) {
        self.destroy_base(MAGLEV_JSON_FILE_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.p().cast::<ostream>().flush();
        self.p().cast::<ofstream>().destroy_base(vtt.add(1));
    }
}

pub unsafe fn print_maglev_graph_as_json_ostream(os: Ptr<ostream>, ad: Ptr<MaglevGraphAsJSON>) -> Ptr<ostream> {
    rt::object!(writer = JSONMaglevGraphWriter::construct(os, ad.graph));
    writer.print();
    os
}

pub unsafe fn print_maglev_graph_as_json(info: Ptr<MaglevCompilationInfo>, graph: Ptr<Graph>, phase: MaglevPhase) {
    if info.trace_json_enabled() {
        rt::object!(json_of = MaglevJsonFile::construct(info, ios_base::APP));
        print_str(
            print_maglev_graph_as_json_ostream(
                print_str(
                    print_str(print_str(json_of.cast(), c"{\"name\":\"".p()), phase_name(phase)),
                    c"\",\"type\":\"maglev_graph\",\"data\":".p(),
                ),
                Ptr::to(&mut as_json(graph)),
            ),
            c"},\n".p(),
        );
    }
}

/// Visualizer hook to finalize the JSON file.
/// We write disassembly and sources here.
pub unsafe fn finalize_maglev_logging(
    isolate: Ptr<Isolate>,
    info: Ptr<MaglevCompilationInfo>,
    graph: Ptr<Graph>,
    code: Handle_2<Code>,
) {
    if !info.trace_json_enabled() {
        return;
    }
    rt::object!(json_of = MaglevJsonFile::construct(info, ios_base::APP));
    // Write disassembly
    print_str(
        print_str(json_of.cast(), c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".p()),
        c",\"data\":\"".p(),
    );
    print_str(json_of.cast(), c"\"}\n],\n".p()); // Close phases array
    // Write sources
    json_print_all_source_with_positions(json_of.cast(), info, graph, isolate);
    print_str(json_of.cast(), c",\n".p());
    json_print_all_bytecode_sources(json_of.cast(), info, graph, isolate);
    print_str(json_of.cast(), c"\n}".p());
}
