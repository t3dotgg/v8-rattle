// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-serializer.cc, src/maglev/maglev-graph-serializer.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_vtable,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::replace::replace;
use crate::lib::__hash_table::{
    __Cr_op_eq_T_T_6fbb5, __Cr_op_ne_T_T_abc4b, __hash_const_iterator___hash_node_i32_void_ptr_ptr, __hash_iterator,
    __hash_node_639c, __hash_node_aab3,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_Handle_SharedFunctionInfo, vector_const_NodeBase_ptr};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::fstream::{filebuf, ofstream};
use crate::lib::ios::{ios, ios_base, ios_vtable};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_3226, unordered_map_b376,
    unordered_map_const_DeoptFrame_ptr_i32, unordered_map_const_VirtualObject_ptr_i32,
};
use crate::lib::unordered_set::{
    unordered_set_const_DeoptFrame_ptr, unordered_set_const_VirtualObject_ptr, unordered_set_i32,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::JSONEscaped;
use crate::src::base::strings::SNPrintF;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBase_Iterator_};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, SharedFunctionInfoRef};
use crate::src::copies::lib::fstream::ofstream_vtable;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::CompactInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    BuiltinContinuationDeoptFrame, ConstructInvokeStubDeoptFrame, DeoptFrame, DeoptFrame_FrameType, DeoptInfo,
    ExceptionHandlerInfo, InlinedAllocation, InlinedArgumentsDeoptFrame, InterpretedDeoptFrame, LazyDeoptInfo, Node,
    NodeBase, OpcodeToString, Phi, ValueNode, ValueRepresentation, VirtualObject, VirtualObjectList,
    VirtualObjectList_Iterator_, deopt_frame_frame_type, opcode, value_representation,
};
use crate::src::maglev::maglev_phase::{MaglevPhase, PhaseName};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::IsString;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String_, SubStringRange, SubStringRange_iterator};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::Print_1_usize_ostream_ref;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, op_shl_AsEscapedUC16ForJSON_ref};
use crate::src::utils::utils::op_shl_BytecodeOffset;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

pub unsafe fn RepresentationSuperscript(repr: ValueRepresentation) -> *const i8 {
    match repr {
        value_representation::kTagged => return c"\\u1D40".as_ptr(),
        value_representation::kInt32 => return c"\\u1D35".as_ptr(),
        value_representation::kUint32 => return c"\\u1D41".as_ptr(),
        value_representation::kFloat64 => return c"\\u1DA0".as_ptr(),
        value_representation::kHoleyFloat64 => return c"\\u02B0\\u1DA0".as_ptr(),
        value_representation::kIntPtr | value_representation::kRawPtr | value_representation::kNone => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::unreachable()
}

pub unsafe fn GetMaglevVisualizerLogFileName(
    info: *mut MaglevCompilationInfo,
    optional_base_dir: *const i8,
    phase: *const i8,
    suffix: *const i8,
) -> unique_ptr_i8_array {
    let mut filename = __Cr_array_b7f31::<i8, 256> { __elems_: [0; 256] };
    rt::local!(debug_name, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(debug_name, MaglevCompilationInfo::function_name(info));
    let _debug_name = rt::guard(debug_name);
    let file_prefix: *const i8 = if MaglevCompilationInfo::is_turbolev(info) {
        (*v8_flags.p()).trace_turbo_file_prefix.value()
    } else {
        (*v8_flags.p()).trace_maglev_file_prefix.value()
    };
    let optimization_id = MaglevCompilationInfo::optimization_id(info);
    if <basic_string<i8>>::__Cr_length_const_f9999(debug_name) > 0 {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(&raw mut filename),
            c"%s-%s-%i".as_ptr(),
            rt::va!(file_prefix, <basic_string<i8>>::__Cr_c_str_const_e0295(debug_name), optimization_id),
        );
    } else {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(&raw mut filename),
            c"%s-none-%i".as_ptr(),
            rt::va!(file_prefix, optimization_id),
        );
    }
    replace(
        __Cr_array_b7f31::<i8, 256>::begin(&raw mut filename),
        __Cr_array_b7f31::<i8, 256>::begin(&raw mut filename).__Cr_op_add_isize_const_972f5(
            __Cr_array_b7f31::<i8, 256>::__Cr_size_const_4e757(&raw const filename) as isize,
        ),
        &(b'/' as i8),
        &(b'_' as i8),
    );
    replace(
        __Cr_array_b7f31::<i8, 256>::begin(&raw mut filename),
        __Cr_array_b7f31::<i8, 256>::begin(&raw mut filename).__Cr_op_add_isize_const_972f5(
            __Cr_array_b7f31::<i8, 256>::__Cr_size_const_4e757(&raw const filename) as isize,
        ),
        &(b' ' as i8),
        &(b'_' as i8),
    );
    replace(
        __Cr_array_b7f31::<i8, 256>::begin(&raw mut filename),
        __Cr_array_b7f31::<i8, 256>::begin(&raw mut filename).__Cr_op_add_isize_const_972f5(
            __Cr_array_b7f31::<i8, 256>::__Cr_size_const_4e757(&raw const filename) as isize,
        ),
        &(b':' as i8),
        &(b'-' as i8),
    );
    rt::local!(base_dir, __Cr_array_b7f31<i8, 256>);
    if !optional_base_dir.is_null() {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(base_dir),
            c"%s%c".as_ptr(),
            rt::va!(optional_base_dir, OS::DirectorySeparator() as i32),
        );
    } else {
        *__Cr_array_b7f31::<i8, 256>::op_index(base_dir, 0) = 0;
    }
    rt::local!(full_filename, __Cr_array_b7f31<i8, 256>);
    if phase.is_null() {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(full_filename),
            c"%s%s.%s".as_ptr(),
            rt::va!(
                __Cr_array_b7f31::<i8, 256>::data(base_dir),
                __Cr_array_b7f31::<i8, 256>::data(&raw mut filename),
                suffix
            ),
        );
    } else {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<256>(full_filename),
            c"%s%s-%s.%s".as_ptr(),
            rt::va!(
                __Cr_array_b7f31::<i8, 256>::data(base_dir),
                __Cr_array_b7f31::<i8, 256>::data(&raw mut filename),
                phase,
                suffix
            ),
        );
    }
    let buffer = rt::operator_new(size_of::<[i8; 256]>()) as *mut i8;
    rt::memcpy_inline(
        buffer as *mut rt::c_void,
        __Cr_array_b7f31::<i8, 256>::data(full_filename) as *const rt::c_void,
        __Cr_array_b7f31::<i8, 256>::__Cr_size_const_4e757(full_filename),
    );
    unique_ptr_i8_array::new_445(buffer)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriter {
    pub deopt_frame_ids_: unordered_map_const_DeoptFrame_ptr_i32,
    pub virtual_object_ids_: unordered_map_const_VirtualObject_ptr_i32,
    pub printed_deopt_frames_: unordered_set_const_DeoptFrame_ptr,
    pub printed_virtual_objects_: unordered_set_const_VirtualObject_ptr,
    pub exception_sources_: unordered_map_3226,
    pub node_to_block_: unordered_map_b376,
    pub next_virtual_id_: i32,
    pub os_: *mut ostream,
    pub graph_: *mut Graph,
    pub labeller_: *mut MaglevGraphLabeller,
}

impl rt::Destroy for JSONMaglevGraphWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSONMaglevGraphWriter) { JSONMaglevGraphWriter::dtor(this) }
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_b376::__Cr_dtor_0fbf7(&raw mut (*this).node_to_block_);
        unordered_map_3226::__Cr_dtor_9c003(&raw mut (*this).exception_sources_);
        unordered_set_const_VirtualObject_ptr::__Cr_dtor_eee2f(&raw mut (*this).printed_virtual_objects_);
        unordered_set_const_DeoptFrame_ptr::__Cr_dtor_eee2f(&raw mut (*this).printed_deopt_frames_);
        unordered_map_const_VirtualObject_ptr_i32::__Cr_dtor_0fbf7(&raw mut (*this).virtual_object_ids_);
        unordered_map_const_DeoptFrame_ptr_i32::__Cr_dtor_0fbf7(&raw mut (*this).deopt_frame_ids_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, graph: *mut Graph) {
        (*this).deopt_frame_ids_ = unordered_map_const_DeoptFrame_ptr_i32::new();
        (*this).virtual_object_ids_ = unordered_map_const_VirtualObject_ptr_i32::new();
        (*this).printed_deopt_frames_ = unordered_set_const_DeoptFrame_ptr::new();
        (*this).printed_virtual_objects_ = unordered_set_const_VirtualObject_ptr::new();
        (*this).exception_sources_ = unordered_map_3226::new();
        (*this).node_to_block_ = unordered_map_b376::new();
        (*this).next_virtual_id_ = 0;
        (*this).os_ = os;
        (*this).graph_ = graph;
        (*this).labeller_ = Graph::graph_labeller(graph);
    }

    #[inline]
    pub unsafe fn Print(this: *mut Self) {
        Self::InitializeVirtualNodeIds(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\n\"nodes\":[".as_ptr());
        Self::PrintNodes(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n],\n\"edges\":[".as_ptr());
        Self::PrintEdges(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n],\n\"blocks\":[".as_ptr());
        Self::PrintBlocks(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n]}".as_ptr());
    }

    #[inline]
    pub unsafe fn PrintDeoptFrameAndDependencies(
        this: *mut Self,
        frame: *const DeoptFrame,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if frame.is_null() {
            return;
        }
        if __Cr_op_ne_T_T_abc4b::<*const DeoptFrame, *const DeoptFrame>(
            unordered_set_const_DeoptFrame_ptr::__Cr_find_T_dff57(
                &raw mut (*this).printed_deopt_frames_,
                &raw const frame,
            ),
            unordered_set_const_DeoptFrame_ptr::__Cr_end_58833(&raw mut (*this).printed_deopt_frames_),
        ) {
            return;
        }
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::PrintDeoptFrameAndDependencies(this, DeoptFrame::parent_const(frame), block, first);
        }
        let vos = DeoptFrame::GetVirtualObjects(frame);
        let mut begin_1 = vos.begin();
        let end_1 = vos.end();
        while begin_1.op_ne(end_1) {
            let vo = *VirtualObjectList_Iterator_::op_deref(&raw mut begin_1);
            Self::PrintVirtualObjectAndDependencies(this, vo, block, first);
            VirtualObjectList_Iterator_::op_inc(&raw mut begin_1);
        }
        let id = *unordered_map_const_DeoptFrame_ptr_i32::__Cr_op_index_T_f7559(
            &raw mut (*this).deopt_frame_ids_,
            &raw const frame,
        );
        Self::PrintDeoptFrameNode(this, frame, id, block, first);
        unordered_set_const_DeoptFrame_ptr::__Cr_insert_T_84699(
            &raw mut (*this).printed_deopt_frames_,
            &raw const frame,
        );
    }

    #[inline]
    pub unsafe fn PrintVirtualObjectAndDependencies(
        this: *mut Self,
        vo: *const VirtualObject,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if vo.is_null() {
            return;
        }
        if __Cr_op_ne_T_T_abc4b::<*const VirtualObject, *const VirtualObject>(
            unordered_set_const_VirtualObject_ptr::__Cr_find_T_dff57(
                &raw mut (*this).printed_virtual_objects_,
                &raw const vo,
            ),
            unordered_set_const_VirtualObject_ptr::__Cr_end_58833(&raw mut (*this).printed_virtual_objects_),
        ) {
            return;
        }
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            if !val.is_null() && NodeBase::Is::<{ NodeBase::opcode_of_VirtualObject }>(&raw const (*val).base.base) {
                Self::PrintVirtualObjectAndDependencies(
                    this,
                    NodeBase::Cast::<VirtualObject>(&raw mut (*val).base.base),
                    block,
                    first,
                );
            }
            i += 1;
        }
        let id = *unordered_map_const_VirtualObject_ptr_i32::__Cr_op_index_T_f7559(
            &raw mut (*this).virtual_object_ids_,
            &raw const vo,
        );
        Self::PrintVirtualObjectNode(this, vo, id, block, first);
        unordered_set_const_VirtualObject_ptr::__Cr_insert_T_84699(
            &raw mut (*this).printed_virtual_objects_,
            &raw const vo,
        );
    }

    #[inline]
    pub unsafe fn PrintNodeAndDependencies(
        this: *mut Self,
        node: *const NodeBase,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if NodeBase::properties(node).has_eager_deopt_info() {
            Self::PrintDeoptFrameAndDependencies(
                this,
                DeoptInfo::top_frame_const(NodeBase::eager_deopt_info_const(node) as *const DeoptInfo),
                block,
                first,
            );
        }
        if NodeBase::properties(node).can_lazy_deopt() {
            Self::PrintDeoptFrameAndDependencies(
                this,
                DeoptInfo::top_frame_const(NodeBase::lazy_deopt_info_const(node) as *const DeoptInfo),
                block,
                first,
            );
        }
        Self::PrintNode(this, node, block, first);
    }

    #[inline]
    pub unsafe fn PrintNodes(this: *mut Self) {
        let mut printer = GraphProcessor::<JSONMaglevGraphWriter_NodePrinter>::maglev_new_JSONMaglevGraphWriter_ptr_JSONMaglevGraphWriter_ptr_ref_147_eacaa(this);
        GraphProcessor::<JSONMaglevGraphWriter_NodePrinter>::maglev_ProcessGraph_Graph_ptr_af639(
            &raw mut printer,
            (*this).graph_,
        );
    }

    #[inline]
    pub unsafe fn PrintNode(this: *mut Self, node: *const NodeBase, block: *const BasicBlock, first: *mut bool) {
        if !*first {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
        }
        *first = false;
        let id = MaglevGraphLabeller::NodeId((*this).labeller_, node);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"id\":".as_ptr()), id),
            c",".as_ptr(),
        );
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(node) {
            let phi = NodeBase::Cast_const::<Phi>(node);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"title\":\"Phi".as_ptr()),
                RepresentationSuperscript(ValueNode::value_representation(phi as *const ValueNode)),
            );
            if Phi::is_exception_phi(phi) {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\\u2091".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\",".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"title\":\"".as_ptr()),
                    OpcodeToString(NodeBase::opcode(node)),
                ),
                c"\",".as_ptr(),
            );
        }
        if !block.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"block_id\":".as_ptr()),
                    BasicBlock::id(block),
                ),
                c",".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"block_id\":0,".as_ptr());
        }
        if NodeBase::Is_ControlNode(node) || NodeBase::properties(node).can_throw() {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"control\":true,".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"op_effects\":\"\"".as_ptr());
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(node) {
            let phi = NodeBase::Cast_const::<Phi>(node);
            {
                let mut t_2 = rt::room!(Register);
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c", \"properties\":\"Owner: ".as_ptr()),
                        {
                            Register::ToString(t_1.p(), {
                                t_2 = Phi::owner(phi);
                                &raw const t_2
                            });
                            t_1.live()
                        },
                    ),
                    c"\"".as_ptr(),
                );
            }
        }
        let provenance = MaglevGraphLabeller::GetNodeProvenance((*this).labeller_, node);
        if (*provenance).position.IsKnown() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                (*this).os_,
                                c", \"sourcePosition\":{\"scriptOffset\":".as_ptr(),
                            ),
                            (*provenance).position.ScriptOffset(),
                        ),
                        c",\"inliningId\":".as_ptr(),
                    ),
                    (*provenance).position.InliningId(),
                ),
                c"}".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"}".as_ptr());
    }

    #[inline]
    pub unsafe fn PrintEdges(this: *mut Self) {
        let mut first = true;
        for block in rt::values(Graph::begin((*this).graph_), Graph::end((*this).graph_)) {
            if BasicBlock::is_dead(block) {
                continue;
            }
            if BasicBlock::has_phi(block) {
                let range_2 = BasicBlock::phis(block);
                let mut begin_2 = <ThreadedListBase<Phi>>::base_begin_1acd5(range_2);
                let end_2 = <ThreadedListBase<Phi>>::end(range_2);
                while !begin_2.op_eq(end_2) {
                    let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_2) as *const Phi;
                    Self::PrintEdgesForNode(this, &raw const (*phi).base.base, block, &raw mut first);
                    <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_2);
                }
            }
            let range_3 = BasicBlock::nodes(block);
            for at_3 in rt::each(ZoneVector::<*mut Node>::begin(range_3), ZoneVector::<*mut Node>::end(range_3)) {
                let node = *at_3 as *const Node;
                if node.is_null() {
                    continue;
                }
                Self::PrintEdgesForNode(this, node as *const NodeBase, block, &raw mut first);
            }
            if !BasicBlock::control_node(block).is_null() {
                Self::PrintEdgesForNode(
                    this,
                    BasicBlock::control_node(block) as *const NodeBase,
                    block,
                    &raw mut first,
                );
            }
        }
        let mut begin_4 = unordered_map_const_DeoptFrame_ptr_i32::begin(&raw mut (*this).deopt_frame_ids_);
        let end_4 = unordered_map_const_DeoptFrame_ptr_i32::end(&raw mut (*this).deopt_frame_ids_);
        while !__Cr_op_eq_T_T_95895::<*const DeoptFrame, i32>(begin_4, end_4) {
            let parts = begin_4.op_deref() as *const pair<*const DeoptFrame, i32>;
            let frame = &raw const (*parts).first;
            let id = &raw const (*parts).second;
            Self::PrintEdgesForDeoptFrame(this, *frame, *id, &raw mut first);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_639c>>::op_inc(&raw mut begin_4);
        }
        let mut begin_5 = unordered_map_const_VirtualObject_ptr_i32::begin(&raw mut (*this).virtual_object_ids_);
        let end_5 = unordered_map_const_VirtualObject_ptr_i32::end(&raw mut (*this).virtual_object_ids_);
        while !__Cr_op_eq_T_T_95895::<*const VirtualObject, i32>(begin_5, end_5) {
            let parts_2 = begin_5.op_deref() as *const pair<*const VirtualObject, i32>;
            let vo = &raw const (*parts_2).first;
            let id = &raw const (*parts_2).second;
            Self::PrintEdgesForVirtualObject(this, *vo, *id, &raw mut first);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_aab3>>::op_inc(&raw mut begin_5);
        }
    }

    #[inline]
    pub unsafe fn PrintEdgesForNode(
        this: *mut Self,
        node: *const NodeBase,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        let target_id = MaglevGraphLabeller::NodeId((*this).labeller_, node);
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node) {
            let input = NodeBase::input_node_const(node, i);
            let source_id = MaglevGraphLabeller::NodeId((*this).labeller_, &raw const (*input).base.base);
            if !*first {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
            }
            *first = false;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"source\":".as_ptr()), source_id),
                c",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"target\":".as_ptr()), target_id),
                c",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"type\":\"value\"}".as_ptr());
            i += 1;
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(node) {
            let phi = NodeBase::Cast_const::<Phi>(node);
            if Phi::is_exception_phi(phi) {
                let it = unordered_map_3226::__Cr_find_T_df6a7(&raw mut (*this).exception_sources_, &raw const block);
                if !__Cr_op_eq_T_T_95895::<*const BasicBlock, vector_const_NodeBase_ptr>(
                    it,
                    unordered_map_3226::end(&raw mut (*this).exception_sources_),
                ) {
                    let mut printed_sources = unordered_set_i32::new();
                    let _printed_sources = rt::guard(&raw mut printed_sources);
                    let range_1 = &raw mut (*it.op_arrow()).second;
                    for source in rt::values(
                        vector_const_NodeBase_ptr::begin(range_1).__i_,
                        vector_const_NodeBase_ptr::end(range_1).__i_,
                    ) {
                        let mut value_source: *const NodeBase = std::ptr::null::<NodeBase>();
                        if Phi::owner(phi).op_eq(Register::virtual_accumulator()) {
                            if NodeBase::opcode(source) == opcode::kThrow {
                                value_source = &raw const (*NodeBase::input_node_const(source, 0)).base.base;
                            } else {
                                value_source = source;
                            }
                        } else if NodeBase::properties(source).can_lazy_deopt() {
                            let handler_info = NodeBase::exception_handler_info_const(source);
                            let non_const_source = source as *mut NodeBase;
                            let lazy_frame = LazyDeoptInfo::GetFrameForExceptionHandler(
                                NodeBase::lazy_deopt_info(non_const_source),
                                handler_info,
                            );
                            value_source = &raw const (*CompactInterpreterFrameState::GetValueOf(
                                InterpretedDeoptFrame::frame_state(lazy_frame),
                                Phi::owner(phi),
                                InterpretedDeoptFrame::unit(lazy_frame),
                            ))
                            .base
                            .base;
                        }
                        if !value_source.is_null() {
                            let source_id = MaglevGraphLabeller::NodeId((*this).labeller_, value_source);
                            if source_id >= 0
                                && __Cr_op_eq_T_T_6fbb5::<i32, i32>(
                                    unordered_set_i32::find_i32_ref(&raw mut printed_sources, &raw const source_id),
                                    unordered_set_i32::__Cr_end_58833(&raw mut printed_sources),
                                )
                            {
                                Self::PrintVirtualEdge(this, source_id, target_id, c"value".as_ptr(), first);
                                unordered_set_i32::__Cr_insert_i32_ref_e32f5(
                                    &raw mut printed_sources,
                                    &raw const source_id,
                                );
                            }
                        }
                    }
                }
            }
        }
        if NodeBase::properties(node).has_eager_deopt_info() {
            let frame_id = *unordered_map_const_DeoptFrame_ptr_i32::op_index_DeoptFrame_ptr_ref(
                &raw mut (*this).deopt_frame_ids_,
                &mut DeoptInfo::top_frame_const(NodeBase::eager_deopt_info_const(node) as *const DeoptInfo),
            );
            Self::PrintVirtualEdge(this, frame_id, target_id, c"frame-state".as_ptr(), first);
        }
        if NodeBase::properties(node).can_lazy_deopt() {
            let frame_id = *unordered_map_const_DeoptFrame_ptr_i32::op_index_DeoptFrame_ptr_ref(
                &raw mut (*this).deopt_frame_ids_,
                &mut DeoptInfo::top_frame_const(NodeBase::lazy_deopt_info_const(node) as *const DeoptInfo),
            );
            Self::PrintVirtualEdge(this, frame_id, target_id, c"frame-state".as_ptr(), first);
        }
        if NodeBase::properties(node).can_throw() {
            let info = NodeBase::exception_handler_info_const(node);
            if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
                let catch_block = ExceptionHandlerInfo::catch_block(info);
                if !catch_block.is_null() {
                    let catch_target_id = MaglevGraphLabeller::NodeId(
                        (*this).labeller_,
                        BasicBlock::control_node(catch_block) as *const NodeBase,
                    );
                    Self::PrintVirtualEdge(this, target_id, catch_target_id, c"control".as_ptr(), first);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn PrintBlocks(this: *mut Self) {
        let mut first = true;
        for block in rt::values(Graph::begin((*this).graph_), Graph::end((*this).graph_)) {
            if BasicBlock::is_dead(block) {
                continue;
            }
            if !first {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
            }
            first = false;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"id\":".as_ptr()),
                    BasicBlock::id(block),
                ),
                c",".as_ptr(),
            );
            let mut type_: *const i8 = c"BLOCK".as_ptr();
            if BasicBlock::is_loop(block) {
                type_ = c"LOOP".as_ptr();
            } else if BasicBlock::is_merge_block(block) {
                type_ = c"MERGE".as_ptr();
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"type\":\"".as_ptr()), type_),
                c"\",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"exception\":".as_ptr()),
                    if BasicBlock::is_exception_handler_block(block) { c"true".as_ptr() } else { c"false".as_ptr() },
                ),
                c",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"deferred\":".as_ptr()),
                    if BasicBlock::is_deferred(block) { c"true".as_ptr() } else { c"false".as_ptr() },
                ),
                c",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"predecessors\":[".as_ptr());
            let mut first_pred = true;
            BasicBlock::maglev_ForEachPredecessor_Lambda_Lambda_ref_const_215_08b93(
                block,
                &mut JSONMaglevGraphWriter_PrintBlocks_Lambda { first_pred: &raw mut first_pred, this_: this },
            );
            if BasicBlock::is_exception_handler_block(block) {
                let it = unordered_map_3226::__Cr_find_T_df6a7(
                    &raw mut (*this).exception_sources_,
                    &raw const block as *const *const BasicBlock,
                );
                if !__Cr_op_eq_T_T_95895::<*const BasicBlock, vector_const_NodeBase_ptr>(
                    it,
                    unordered_map_3226::end(&raw mut (*this).exception_sources_),
                ) {
                    let mut pred_ids = unordered_set_i32::new();
                    let _pred_ids = rt::guard(&raw mut pred_ids);
                    let range_2 = &raw mut (*it.op_arrow()).second;
                    for source in rt::values(
                        vector_const_NodeBase_ptr::begin(range_2).__i_,
                        vector_const_NodeBase_ptr::end(range_2).__i_,
                    ) {
                        let block_it =
                            unordered_map_b376::__Cr_find_T_d7085(&raw mut (*this).node_to_block_, &raw const source);
                        if !__Cr_op_eq_T_T_95895::<*const NodeBase, *const BasicBlock>(
                            block_it,
                            unordered_map_b376::end(&raw mut (*this).node_to_block_),
                        ) {
                            unordered_set_i32::__Cr_insert_i32_ref_d5794(
                                &raw mut pred_ids,
                                &mut (BasicBlock::id((*block_it.op_arrow()).second) as i32),
                            );
                        }
                    }
                    let mut begin_3 = unordered_set_i32::__Cr_begin_aca29(&raw mut pred_ids);
                    let end_3 = unordered_set_i32::__Cr_end_58833(&raw mut pred_ids);
                    while __Cr_op_ne_T_T_abc4b::<i32, i32>(begin_3, end_3) {
                        let pred_id = *begin_3.op_deref();
                        if !first_pred {
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c", ".as_ptr());
                        }
                        first_pred = false;
                        ostream::op_shl_i32((*this).os_, pred_id);
                        __hash_const_iterator___hash_node_i32_void_ptr_ptr::op_inc(&raw mut begin_3);
                    }
                }
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"]}".as_ptr());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriter_PrintBlocks_Lambda {
    pub first_pred: *mut bool,
    pub this_: *mut JSONMaglevGraphWriter,
}

impl JSONMaglevGraphWriter_PrintBlocks_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: *mut BasicBlock) {
        if !*(*this).first_pred {
            op_shl_char_traits_i8_i8_ptr((*(*this).this_).os_, c", ".as_ptr());
        }
        *(*this).first_pred = false;
        ostream::op_shl_u32((*(*this).this_).os_, BasicBlock::id(pred));
    }
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn InitializeVirtualNodeIds(this: *mut Self) {
        (*this).next_virtual_id_ = MaglevGraphLabeller::max_node_id((*this).labeller_).wrapping_add(1);
        let mut assigner = GraphProcessor::<JSONMaglevGraphWriter_VirtualIdAssigner>::maglev_new_JSONMaglevGraphWriter_ptr_JSONMaglevGraphWriter_ptr_ref_147_c7e0a(this);
        GraphProcessor::<JSONMaglevGraphWriter_VirtualIdAssigner>::maglev_ProcessGraph_Graph_ptr_b5cfd(
            &raw mut assigner,
            (*this).graph_,
        );
    }

    #[inline]
    pub unsafe fn RegisterExceptionInfo(this: *mut Self, node: *const NodeBase, block: *const BasicBlock) {
        if NodeBase::properties(node).can_throw() {
            let info = NodeBase::exception_handler_info_const(node);
            if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
                let catch_block = ExceptionHandlerInfo::catch_block(info);
                if !catch_block.is_null() {
                    vector_const_NodeBase_ptr::__Cr_push_back_T_7444b(
                        unordered_map_3226::op_index_BasicBlock_ptr_ref(
                            &raw mut (*this).exception_sources_,
                            &raw const catch_block as *const *const BasicBlock,
                        ),
                        node,
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RegisterDeoptInfo(this: *mut Self, node: *const NodeBase) {
        if NodeBase::properties(node).has_eager_deopt_info() {
            Self::RegisterDeoptFrame(
                this,
                DeoptInfo::top_frame_const(NodeBase::eager_deopt_info_const(node) as *const DeoptInfo),
            );
        }
        if NodeBase::properties(node).can_lazy_deopt() {
            Self::RegisterDeoptFrame(
                this,
                DeoptInfo::top_frame_const(NodeBase::lazy_deopt_info_const(node) as *const DeoptInfo),
            );
        }
    }

    #[inline]
    pub unsafe fn RegisterDeoptFrame(this: *mut Self, frame: *const DeoptFrame) {
        if frame.is_null() {
            return;
        }
        if !__Cr_op_eq_T_T_95895::<*const DeoptFrame, i32>(
            unordered_map_const_DeoptFrame_ptr_i32::__Cr_find_T_d7085(
                &raw mut (*this).deopt_frame_ids_,
                &raw const frame,
            ),
            unordered_map_const_DeoptFrame_ptr_i32::end(&raw mut (*this).deopt_frame_ids_),
        ) {
            return;
        }
        let v_1 = (*this).next_virtual_id_;
        (*this).next_virtual_id_ = v_1.wrapping_add(1);
        *unordered_map_const_DeoptFrame_ptr_i32::__Cr_op_index_T_f7559(
            &raw mut (*this).deopt_frame_ids_,
            &raw const frame,
        ) = v_1;
        let vos = DeoptFrame::GetVirtualObjects(frame);
        let mut begin_1 = vos.begin();
        let end_1 = vos.end();
        while begin_1.op_ne(end_1) {
            let vo = *VirtualObjectList_Iterator_::op_deref(&raw mut begin_1);
            Self::RegisterVirtualObject(this, vo);
            VirtualObjectList_Iterator_::op_inc(&raw mut begin_1);
        }
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::RegisterDeoptFrame(this, DeoptFrame::parent_const(frame));
        }
    }

    #[inline]
    pub unsafe fn RegisterVirtualObject(this: *mut Self, vo: *const VirtualObject) {
        if vo.is_null() {
            return;
        }
        if !__Cr_op_eq_T_T_95895::<*const VirtualObject, i32>(
            unordered_map_const_VirtualObject_ptr_i32::__Cr_find_T_d7085(
                &raw mut (*this).virtual_object_ids_,
                &raw const vo,
            ),
            unordered_map_const_VirtualObject_ptr_i32::end(&raw mut (*this).virtual_object_ids_),
        ) {
            return;
        }
        let v_1 = (*this).next_virtual_id_;
        (*this).next_virtual_id_ = v_1.wrapping_add(1);
        *unordered_map_const_VirtualObject_ptr_i32::__Cr_op_index_T_f7559(
            &raw mut (*this).virtual_object_ids_,
            &raw const vo,
        ) = v_1;
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            if !val.is_null() && NodeBase::Is::<{ NodeBase::opcode_of_VirtualObject }>(&raw const (*val).base.base) {
                Self::RegisterVirtualObject(this, NodeBase::Cast::<VirtualObject>(&raw mut (*val).base.base));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn GetValueNodeId(this: *mut Self, mut val: *const ValueNode, vos: *const VirtualObjectList) -> i32 {
        val = ValueNode::UnwrapIdentities_const(val);
        if NodeBase::Is::<{ NodeBase::opcode_of_VirtualObject }>(&raw const (*val).base.base) {
            let it = unordered_map_const_VirtualObject_ptr_i32::__Cr_find_T_d7085(
                &raw mut (*this).virtual_object_ids_,
                &NodeBase::Cast_const::<VirtualObject>(&raw const (*val).base.base),
            );
            return (*it.op_arrow()).second;
        }
        if NodeBase::opcode(&raw const (*val).base.base) == opcode::kInlinedAllocation && !(*vos).is_empty() {
            let alloc_ = NodeBase::Cast_const::<InlinedAllocation>(&raw const (*val).base.base);
            if InlinedAllocation::HasBeenAnalysed(alloc_) && InlinedAllocation::HasBeenElided(alloc_) {
                let vo = VirtualObjectList::FindAllocatedWith(vos, alloc_);
                if !vo.is_null() {
                    let it = unordered_map_const_VirtualObject_ptr_i32::__Cr_find_T_d7085(
                        &raw mut (*this).virtual_object_ids_,
                        &raw const vo as *const *const VirtualObject,
                    );
                    return (*it.op_arrow()).second;
                }
            }
        }
        MaglevGraphLabeller::NodeId((*this).labeller_, &raw const (*val).base.base)
    }

    #[inline]
    pub unsafe fn PrintDeoptFrameNode(
        this: *mut Self,
        frame: *const DeoptFrame,
        id: i32,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if !*first {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
        }
        *first = false;
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"id\":".as_ptr()), id),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"title\":\"*".as_ptr()),
                Self::FrameTypeToString(this, DeoptFrame::type_(frame)),
            ),
            c"\",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"block_id\":".as_ptr()),
                BasicBlock::id(block),
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"op_effects\":\"\",".as_ptr());
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"properties\":\"".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"Type: ".as_ptr()),
                Self::FrameTypeToString(this, DeoptFrame::type_(frame)),
            ),
            c"\\n".as_ptr(),
        );
        if DeoptFrame::type_(frame) == deopt_frame_frame_type::kInterpretedFrame {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_BytecodeOffset(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"Bytecode offset: ".as_ptr()),
                    InterpretedDeoptFrame::bytecode_position(DeoptFrame::as_interpreted_const(frame)),
                ),
                c"\\n".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"Func: ".as_ptr()),
                rt::scoped(SharedFunctionInfo::DebugNameCStr(
                    SharedFunctionInfoRef::object(&DeoptFrame::GetSharedFunctionInfo(frame))
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ))
                .0
                .get(),
            ),
            c"\\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"".as_ptr());
        let pos = DeoptFrame::GetSourcePosition(frame);
        if pos.IsKnown() {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                (*this).os_,
                                c", \"sourcePosition\":{\"scriptOffset\":".as_ptr(),
                            ),
                            pos.ScriptOffset(),
                        ),
                        c",\"inliningId\":".as_ptr(),
                    ),
                    pos.InliningId(),
                ),
                c"}".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"}".as_ptr());
    }

    #[inline]
    pub unsafe fn FrameTypeToString(this: *mut Self, type_: DeoptFrame_FrameType) -> *const i8 {
        match type_ {
            deopt_frame_frame_type::kInterpretedFrame => return c"FrameState".as_ptr(),
            deopt_frame_frame_type::kInlinedArgumentsFrame => return c"InlinedArgumentsFrame".as_ptr(),
            deopt_frame_frame_type::kConstructInvokeStubFrame => return c"ConstructInvokeStubFrame".as_ptr(),
            deopt_frame_frame_type::kBuiltinContinuationFrame => return c"BuiltinContinuationFrame".as_ptr(),
            _ => {}
        }
        c"UnknownFrame".as_ptr()
    }

    #[inline]
    pub unsafe fn PrintVirtualObjectNode(
        this: *mut Self,
        vo: *const VirtualObject,
        id: i32,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if !*first {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
        }
        *first = false;
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"id\":".as_ptr()), id),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"title\":\"*VirtualObject[#".as_ptr()),
                VirtualObject::id(vo),
            ),
            c"]\",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"block_id\":".as_ptr()),
                BasicBlock::id(block),
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"op_effects\":\"\",".as_ptr());
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"properties\":\"".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"Slots: ".as_ptr()),
                VirtualObject::slot_count(vo),
            ),
            c"\\n".as_ptr(),
        );
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"  slot ".as_ptr()), i),
                c": ".as_ptr(),
            );
            if !val.is_null() {
                if NodeBase::Is::<{ NodeBase::opcode_of_VirtualObject }>(&raw const (*val).base.base) {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"VirtualObject[#".as_ptr()),
                            VirtualObject::id(NodeBase::Cast::<VirtualObject>(&raw mut (*val).base.base)),
                        ),
                        c"]".as_ptr(),
                    );
                } else {
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                (*this).os_,
                                OpcodeToString(NodeBase::opcode(&raw const (*val).base.base)),
                            ),
                            c"n".as_ptr(),
                        ),
                        MaglevGraphLabeller::NodeId((*this).labeller_, &raw const (*val).base.base),
                    );
                }
            } else {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"empty".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\\n".as_ptr());
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"".as_ptr());
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"}".as_ptr());
    }

    #[inline]
    pub unsafe fn PrintVirtualEdge(
        this: *mut Self,
        source_id: i32,
        target_id: i32,
        type_: *const i8,
        first: *mut bool,
    ) {
        if !*first {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
        }
        *first = false;
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"source\":".as_ptr()), source_id),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"target\":".as_ptr()), target_id),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"type\":\"".as_ptr()), type_),
            c"\"}".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn PrintEdgesForDeoptFrame(
        this: *mut Self,
        frame: *const DeoptFrame,
        mut id: i32,
        mut first: *mut bool,
    ) {
        if !DeoptFrame::parent_const(frame).is_null() {
            let parent_id = *unordered_map_const_DeoptFrame_ptr_i32::op_index_DeoptFrame_ptr_ref(
                &raw mut (*this).deopt_frame_ids_,
                &mut DeoptFrame::parent_const(frame),
            );
            Self::PrintVirtualEdge(this, parent_id, id, c"frame-state".as_ptr(), first);
        }
        let mut vos = DeoptFrame::GetVirtualObjects(frame);
        if DeoptFrame::type_(frame) == deopt_frame_frame_type::kInterpretedFrame {
            let state = InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_const(frame));
            let unit = InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(frame));
            CompactInterpreterFrameState::maglev_ForEachParameter_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_129_2de02(state, unit, &mut JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_549 { this_: this, vos: &raw mut vos, id: &raw mut id, first: &raw mut first });
            CompactInterpreterFrameState::maglev_ForEachLocal_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_145_ca048(state, unit, &mut JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_555 { this_: this, vos: &raw mut vos, id: &raw mut id, first: &raw mut first });
            if BytecodeLivenessState::AccumulatorIsLive(CompactInterpreterFrameState::liveness(state)) {
                let val = *CompactInterpreterFrameState::accumulator_const(state, unit);
                if !val.is_null() {
                    let val_id = Self::GetValueNodeId(this, val, &raw const vos);
                    Self::PrintVirtualEdge(this, val_id, id, c"frame-state".as_ptr(), first);
                }
            }
            let closure = InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted_const(frame));
            if !closure.is_null() {
                let closure_id = Self::GetValueNodeId(this, closure, &raw const vos);
                Self::PrintVirtualEdge(this, closure_id, id, c"frame-state".as_ptr(), first);
            }
        } else if DeoptFrame::type_(frame) == deopt_frame_frame_type::kInlinedArgumentsFrame {
            let closure = InlinedArgumentsDeoptFrame::closure_const(DeoptFrame::as_inlined_arguments_const(frame));
            if !closure.is_null() {
                let closure_id = Self::GetValueNodeId(this, closure, &raw const vos);
                Self::PrintVirtualEdge(this, closure_id, id, c"frame-state".as_ptr(), first);
            }
            let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_const(frame));
            for val in rt::values(range_1.begin(), range_1.end()) {
                if !val.is_null() {
                    let val_id = Self::GetValueNodeId(this, val, &raw const vos);
                    Self::PrintVirtualEdge(this, val_id, id, c"frame-state".as_ptr(), first);
                }
            }
        } else if DeoptFrame::type_(frame) == deopt_frame_frame_type::kConstructInvokeStubFrame {
            let receiver = ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub_const(frame));
            if !receiver.is_null() {
                let receiver_id = Self::GetValueNodeId(this, receiver, &raw const vos);
                Self::PrintVirtualEdge(this, receiver_id, id, c"frame-state".as_ptr(), first);
            }
            let context = ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub_const(frame));
            if !context.is_null() {
                let context_id = Self::GetValueNodeId(this, context, &raw const vos);
                Self::PrintVirtualEdge(this, context_id, id, c"frame-state".as_ptr(), first);
            }
        } else if DeoptFrame::type_(frame) == deopt_frame_frame_type::kBuiltinContinuationFrame {
            let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_const(frame));
            for val in rt::values(range_2.begin(), range_2.end()) {
                if !val.is_null() {
                    let val_id = Self::GetValueNodeId(this, val, &raw const vos);
                    Self::PrintVirtualEdge(this, val_id, id, c"frame-state".as_ptr(), first);
                }
            }
            let context =
                BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation_const(frame));
            if !context.is_null() {
                let context_id = Self::GetValueNodeId(this, context, &raw const vos);
                Self::PrintVirtualEdge(this, context_id, id, c"frame-state".as_ptr(), first);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_549 {
    pub this_: *mut JSONMaglevGraphWriter,
    pub vos: *mut VirtualObjectList,
    pub id: *mut i32,
    pub first: *mut *mut bool,
}

impl JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_549 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: *mut ValueNode, reg: Register) {
        if !val.is_null() {
            let val_id = JSONMaglevGraphWriter::GetValueNodeId((*this).this_, val, (*this).vos);
            JSONMaglevGraphWriter::PrintVirtualEdge(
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
pub struct JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_555 {
    pub this_: *mut JSONMaglevGraphWriter,
    pub vos: *mut VirtualObjectList,
    pub id: *mut i32,
    pub first: *mut *mut bool,
}

impl JSONMaglevGraphWriter_PrintEdgesForDeoptFrame_Lambda_555 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: *mut ValueNode, reg: Register) {
        if !val.is_null() {
            let val_id = JSONMaglevGraphWriter::GetValueNodeId((*this).this_, val, (*this).vos);
            JSONMaglevGraphWriter::PrintVirtualEdge(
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
    pub unsafe fn PrintEdgesForVirtualObject(this: *mut Self, vo: *const VirtualObject, id: i32, first: *mut bool) {
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            if !val.is_null() {
                let val_id = Self::GetValueNodeId(this, val, &VirtualObjectList::new());
                Self::PrintVirtualEdge(this, val_id, id, c"frame-state".as_ptr(), first);
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriter_VirtualIdAssigner {
    pub writer_: *mut JSONMaglevGraphWriter,
}

impl JSONMaglevGraphWriter_VirtualIdAssigner {
    #[inline]
    pub unsafe fn new(writer: *mut JSONMaglevGraphWriter) -> Self { Self { writer_: writer } }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        *unordered_map_b376::__Cr_op_index_T_dabe3(
            &raw mut (*(*this).writer_).node_to_block_,
            &raw const node as *const *const NodeBase,
        ) = ProcessingState::block(state);
        JSONMaglevGraphWriter::RegisterDeoptInfo((*this).writer_, node);
        JSONMaglevGraphWriter::RegisterExceptionInfo((*this).writer_, node, ProcessingState::block(state));
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriter_NodePrinter {
    pub writer_: *mut JSONMaglevGraphWriter,
    pub first_: bool,
}

impl JSONMaglevGraphWriter_NodePrinter {
    #[inline]
    pub unsafe fn new(writer: *mut JSONMaglevGraphWriter) -> Self { Self { writer_: writer, first_: true } }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        JSONMaglevGraphWriter::PrintNodeAndDependencies(
            (*this).writer_,
            node,
            ProcessingState::block(state),
            &raw mut (*this).first_,
        );
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceIdAssigner {
    pub printed_: vector_Handle_SharedFunctionInfo,
}

impl rt::Destroy for SourceIdAssigner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceIdAssigner) { SourceIdAssigner::dtor(this) }
}

impl SourceIdAssigner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Handle_SharedFunctionInfo::__Cr_dtor_6810b(&raw mut (*this).printed_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, reserve: usize) {
        (*this).printed_ = vector_Handle_SharedFunctionInfo::new();
        vector_Handle_SharedFunctionInfo::__Cr_reserve_usize_4df19(&raw mut (*this).printed_, reserve);
    }

    #[inline]
    pub unsafe fn GetIdFor(this: *mut Self, shared: Handle<SharedFunctionInfo>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < vector_Handle_SharedFunctionInfo::size(&raw const (*this).printed_) {
            if (*vector_Handle_SharedFunctionInfo::__Cr_at_usize_ca7ed(&raw mut (*this).printed_, i as usize))
                .base
                .is_identical_to(shared.base)
            {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        let source_id = vector_Handle_SharedFunctionInfo::size(&raw const (*this).printed_) as i32;
        vector_Handle_SharedFunctionInfo::__Cr_push_back_T_7444b(&raw mut (*this).printed_, shared);
        source_id
    }
}

pub unsafe fn JsonPrintAllSourceWithPositions(
    os: *mut ostream,
    info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
    isolate: *mut Isolate,
) {
    op_shl_char_traits_i8_i8_ptr(os, c"\"sources\" : {".as_ptr());
    let shared_info = SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
        MaglevCompilationInfo::toplevel_compilation_unit(info),
    ));
    let script: DirectHandle<Script> = if shared_info.base.is_null()
        || SharedFunctionInfo::script(shared_info.internal_op_arrow_const_e867b().op_arrow())
            .base
            .op_eq::<1>(Tagged_Object::new().base)
    {
        DirectHandle::<Script>::new()
    } else {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared_info.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    };
    JsonPrintFunctionSource(
        os,
        -1,
        MaglevCompilationInfo::function_name(info),
        script,
        isolate,
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_info),
        true,
    );
    let inlined = Graph::inlined_functions(graph) as *const ZoneVector<OptimizedCompilationInfo_InlinedFunctionHolder>;
    rt::local!(id_assigner, SourceIdAssigner);
    SourceIdAssigner::ctor(
        id_assigner,
        ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::size(Graph::inlined_functions(graph)),
    );
    let _id_assigner = rt::guard(id_assigner);
    let mut id: u32 = 0;
    while (id as usize) < ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::size(inlined) {
        op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        let shared =
            (*ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::op_index_const(inlined, id as usize))
                .shared_info;
        let source_id = SourceIdAssigner::GetIdFor(id_assigner, shared);
        {
            rt::temp!(t_2, unique_ptr_i8_array);
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                (*{
                    *t_2.p() = SharedFunctionInfo::DebugNameCStr(shared.internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            JsonPrintFunctionSource(
                os,
                source_id,
                t_1.live(),
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(shared.internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
                true,
            );
        }
        id = id.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

pub unsafe fn JsonPrintBytecodeSource(
    os: *mut ostream,
    source_id: i32,
    function_name: *const basic_string<i8>,
    bytecode_array: DirectHandle<BytecodeArray>,
    feedback_vector: internal_Tagged_c3d49<FeedbackVector>,
) {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), source_id),
        c"\" : {".as_ptr(),
    );
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"sourceId\": ".as_ptr()), source_id);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(os, c", \"functionName\": \"".as_ptr()),
            function_name,
        ),
        c"\"".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(os, c", \"bytecodeSource\": ".as_ptr());
    BytecodeArray::PrintJson(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), os);
    op_shl_char_traits_i8_i8_ptr(os, c", \"feedbackVector\": \"".as_ptr());
    if !feedback_vector.base.is_null() {
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Print_1_usize_ostream_ref(
            feedback_vector.base.base,
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        let mut s = rt::room!(basic_string<i8>);
        stringstream::str__const(&raw mut s, stream);
        let _s = rt::guard(&raw mut s);
        for c in
            rt::values(<basic_string<i8>>::__Cr_begin_97e26(&raw mut s).__i_, <basic_string<i8>>::end(&raw mut s).__i_)
        {
            if c as u8 == b'\n' {
                op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
            } else if c as u8 == b'"' {
                op_shl_char_traits_i8_i8_ptr(os, c"\\\"".as_ptr());
            } else if c == 92 {
                op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
            } else {
                op_shl_char_traits_i8(os, c);
            }
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"}".as_ptr());
}

pub unsafe fn JsonPrintAllBytecodeSources(
    os: *mut ostream,
    info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
    isolate: *mut Isolate,
) {
    op_shl_char_traits_i8_i8_ptr(os, c"\"bytecodeSources\" : {".as_ptr());
    let bytecode_array = DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayRef::object(
        &MaglevCompilationUnit::bytecode(MaglevCompilationInfo::toplevel_compilation_unit(info)),
    ));
    let feedback_vector = JSFunction::feedback_vector(
        MaglevCompilationInfo::toplevel_function(info).internal_op_arrow_const_e867b().op_arrow(),
    );
    JsonPrintBytecodeSource(os, -1, MaglevCompilationInfo::function_name(info), bytecode_array, feedback_vector);
    let inlined = Graph::inlined_functions(graph) as *const ZoneVector<OptimizedCompilationInfo_InlinedFunctionHolder>;
    rt::local!(id_assigner, SourceIdAssigner);
    SourceIdAssigner::ctor(
        id_assigner,
        ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::size(Graph::inlined_functions(graph)),
    );
    let _id_assigner = rt::guard(id_assigner);
    let mut id: u32 = 0;
    while (id as usize) < ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::size(inlined) {
        let shared =
            (*ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::op_index_const(inlined, id as usize))
                .shared_info;
        op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        let source_id = SourceIdAssigner::GetIdFor(id_assigner, shared);
        {
            rt::temp!(t_2, unique_ptr_i8_array);
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                (*{
                    *t_2.p() = SharedFunctionInfo::DebugNameCStr(shared.internal_op_arrow_const_e867b().op_arrow());
                    t_2.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            JsonPrintBytecodeSource(
                os,
                source_id,
                t_1.live(),
                DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(
                    (*ZoneVector::<OptimizedCompilationInfo_InlinedFunctionHolder>::op_index_const(
                        inlined,
                        id as usize,
                    ))
                    .bytecode_array,
                ),
                <internal_Tagged_c3d49<FeedbackVector>>::new(),
            );
        }
        id = id.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

pub unsafe fn JsonPrintFunctionSource(
    os: *mut ostream,
    source_id: i32,
    function_name: *const basic_string<i8>,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    shared: DirectHandle<SharedFunctionInfo>,
    with_key: bool,
) {
    if with_key {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr()), source_id),
            c"\" : ".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os, c"{ ".as_ptr());
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\"sourceId\": ".as_ptr()), source_id);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(os, c", \"functionName\": \"".as_ptr()),
            function_name,
        ),
        c"\" ".as_ptr(),
    );
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    if !script.is_null()
        && !IsUndefined_Tagged_HeapObject(script.internal_op_deref_const_6bcd5().base)
        && !shared.is_null()
    {
        let source_name = Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceName\": \"".as_ptr());
        if IsString(source_name) {
            rt::local!(escaped_name, ostringstream);
            ostringstream::ctor(escaped_name);
            let _escaped_name = rt::guard(escaped_name);
            op_shl_char_traits_i8_i8_ptr(
                escaped_name as *mut ostream,
                rt::scoped(String_::ToCString(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        source_name,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
            {
                rt::temp!(t_1, JSONEscaped);
                JSONEscaped::ctor_ostringstream_ref(t_1.p(), escaped_name);
                crate::src::base::string_format::op_shl(os, t_1.live());
            }
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
        start = SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        end = SharedFunctionInfo::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceText\": \"".as_ptr());
        if !IsUndefined_Tagged_HeapObject(
            Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let len = SharedFunctionInfo::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .wrapping_sub(start);
            let mut source = SubStringRange::new(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                &raw const no_gc,
                start,
                len,
            );
            {
                let mut begin_1 = rt::room!(SubStringRange_iterator);
                SubStringRange::begin(&raw mut begin_1, &raw mut source);
                let mut end_1 = rt::room!(SubStringRange_iterator);
                SubStringRange::end(&raw mut end_1, &raw mut source);
                while SubStringRange_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                    let c = SubStringRange_iterator::op_deref(&raw mut begin_1);
                    op_shl_AsEscapedUC16ForJSON_ref(os, &AsEscapedUC16ForJSON::new(c));
                    SubStringRange_iterator::op_inc(&raw mut begin_1);
                }
            }
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceName\": \"\"".as_ptr());
        op_shl_char_traits_i8_i8_ptr(os, c", \"sourceText\": \"\"".as_ptr());
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", \"startPosition\": ".as_ptr()), start);
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", \"endPosition\": ".as_ptr()), end);
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
}

impl MaglevJsonFile {
    pub unsafe fn ctor(this: *mut Self, info: *mut MaglevCompilationInfo, mode: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base(this, MaglevJsonFile_VTT.p() as *const *const rt::Table, info, mode);
    }

    pub unsafe fn ctor_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        info: *mut MaglevCompilationInfo,
        mode: u32,
    ) {
        ofstream::ctor_base_i8_ptr(
            this as *mut ofstream,
            vtt.add(1),
            rt::scoped(GetMaglevVisualizerLogFileName(
                info,
                (*v8_flags.p()).trace_turbo_path.to_i8_ptr(),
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

    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, MaglevJsonFile_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        ostream::flush(this as *mut ostream);
        ofstream::dtor_base(this as *mut ofstream, vtt.add(1));
    }
}

pub unsafe fn op_shl(os: *mut ostream, ad: *const MaglevGraphAsJSON) -> *mut ostream {
    rt::local!(writer, JSONMaglevGraphWriter);
    JSONMaglevGraphWriter::ctor(writer, os, (*ad).graph);
    let _writer = rt::guard(writer);
    JSONMaglevGraphWriter::Print(writer);
    os
}

pub unsafe fn PrintMaglevGraphAsJSON(info: *mut MaglevCompilationInfo, graph: *mut Graph, phase: MaglevPhase) {
    if MaglevCompilationInfo::trace_json_enabled(info) {
        rt::local!(json_of, MaglevJsonFile);
        MaglevJsonFile::ctor(json_of, info, ios_base::app);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"name\":\"".as_ptr()),
                        PhaseName(phase),
                    ),
                    c"\",\"type\":\"maglev_graph\",\"data\":".as_ptr(),
                ),
                &AsJSON(graph),
            ),
            c"},\n".as_ptr(),
        );
    }
}

/// Visualizer hook to finalize the JSON file.
/// We write disassembly and sources here.
pub unsafe fn FinalizeMaglevLogging(
    isolate: *mut Isolate,
    info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
    code: Handle<Code>,
) {
    if !MaglevCompilationInfo::trace_json_enabled(info) {
        return;
    }
    rt::local!(json_of, MaglevJsonFile);
    MaglevJsonFile::ctor(json_of, info, ios_base::app);
    let _json_of = rt::guard(json_of);
    // Write disassembly
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            json_of as *mut ostream,
            c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
        ),
        c",\"data\":\"".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\"}\n],\n".as_ptr()); // Close phases array
    // Write sources
    JsonPrintAllSourceWithPositions(json_of as *mut ostream, info, graph, isolate);
    op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c",\n".as_ptr());
    JsonPrintAllBytecodeSources(json_of as *mut ostream, info, graph, isolate);
    op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\n}".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphAsJSON {
    pub graph: *mut Graph,
}

#[inline]
pub unsafe fn AsJSON(graph: *mut Graph) -> MaglevGraphAsJSON { MaglevGraphAsJSON { graph } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevJsonFile_vtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevJsonFile),
    pub delete: unsafe extern "C" fn(*mut MaglevJsonFile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevJsonFile {
    pub vptr: *const rt::Table,
    pub __sb_: filebuf,
    pub base: ios,
}

impl rt::Destroy for MaglevJsonFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevJsonFile) { MaglevJsonFile::dtor(this) }
}

unsafe extern "C" fn MaglevJsonFile_VTABLE_0(p0: *mut MaglevJsonFile) { MaglevJsonFile::dtor(p0) }
unsafe extern "C" fn MaglevJsonFile_VTABLE_1(p0: *mut MaglevJsonFile) {
    MaglevJsonFile::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn MaglevJsonFile_VTABLE_2(p0: *mut ios) {
    MaglevJsonFile::dtor((p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)) as *mut MaglevJsonFile)
}
unsafe extern "C" fn MaglevJsonFile_VTABLE_3(p0: *mut ios) {
    MaglevJsonFile::dtor((p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)) as *mut MaglevJsonFile);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)) as *mut rt::c_void);
}
pub static MaglevJsonFile_VTABLE: rt::Const<(rt::VTableOf<MaglevJsonFile_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(MaglevJsonFile, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MaglevJsonFile_vtable { destroy: MaglevJsonFile_VTABLE_0, delete: MaglevJsonFile_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(MaglevJsonFile, base) as isize)],
            offset_to_top: -(offset_of!(MaglevJsonFile, base) as isize),
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: MaglevJsonFile_VTABLE_2, delete: MaglevJsonFile_VTABLE_3 },
        },
    ));

unsafe extern "C" fn MaglevJsonFile_VTT_0(p0: *mut ofstream) { ofstream::dtor(p0) }
unsafe extern "C" fn MaglevJsonFile_VTT_1(p0: *mut ofstream) {
    ofstream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn MaglevJsonFile_VTT_2(p0: *mut ios) {
    ofstream::dtor((p0 as *mut u8).sub(offset_of!(ofstream, base)) as *mut ofstream)
}
unsafe extern "C" fn MaglevJsonFile_VTT_3(p0: *mut ios) {
    ofstream::dtor((p0 as *mut u8).sub(offset_of!(ofstream, base)) as *mut ofstream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ofstream, base)) as *mut rt::c_void);
}
unsafe extern "C" fn MaglevJsonFile_VTT_4(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn MaglevJsonFile_VTT_5(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn MaglevJsonFile_VTT_6(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(176) as *mut ostream) }
unsafe extern "C" fn MaglevJsonFile_VTT_7(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(176) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
static MaglevJsonFile_VTT_TABLES: rt::Const<(
    rt::VTableOf<ofstream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ofstream_vtable { destroy: MaglevJsonFile_VTT_0, delete: MaglevJsonFile_VTT_1 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: MaglevJsonFile_VTT_2, delete: MaglevJsonFile_VTT_3 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable { destroy: MaglevJsonFile_VTT_4, delete: MaglevJsonFile_VTT_5 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: MaglevJsonFile_VTT_6, delete: MaglevJsonFile_VTT_7 },
    },
));
pub static MaglevJsonFile_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const MaglevJsonFile_VTABLE.0.0.slots as *const rt::Table,
    &raw const MaglevJsonFile_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const MaglevJsonFile_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const MaglevJsonFile_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const MaglevJsonFile_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const MaglevJsonFile_VTABLE.0.1.slots as *const rt::Table,
]);
