// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-visualizer.cc, src/compiler/turboshaft/graph-visualizer.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__functional::function::{__Cr_function_fn_6139c, __Cr_function_fn_bda26};
use crate::lib::__memory::allocator::allocator;
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ac348};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turbofan_graph_visualizer::{
    AsJSON_SourcePosition_ref, op_shl_NodeOriginAsJSON_ref, op_shl_SourcePositionAsJSON_ref,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{OpcodeName, Operation, OperationT, StoreOp, op_shl_OpEffects};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl JSONTurboshaftGraphWriter {
    pub unsafe fn ctor(
        this: *mut Self,
        os: *mut ostream,
        turboshaft_graph: *const Graph,
        origins: *mut NodeOriginTable,
        zone: *mut Zone,
    ) {
        (*this).os_ = os;
        (*this).zone_ = zone;
        (*this).turboshaft_graph_ = turboshaft_graph;
        (*this).origins_ = origins;
    }

    pub unsafe fn Print(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\n\"nodes\":[".as_ptr());
        Self::PrintNodes(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n],\n\"edges\":[".as_ptr());
        Self::PrintEdges(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n],\n\"blocks\":[".as_ptr());
        Self::PrintBlocks(this);
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n]}".as_ptr());
    }

    pub unsafe fn PrintNodes(this: *mut Self) {
        let mut first = true;
        let range_1 = Graph::blocks_const((*this).turboshaft_graph_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while !begin_1.op_eq(end_1) {
            'next: {
                let block = begin_1.op_deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !Block::IsComplete(block) {
                    break 'next;
                }
                let range_2 = Graph::operations_const((*this).turboshaft_graph_, block);
                let mut begin_2 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_2);
                let end_2 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_2);
                    let index = Graph::Index((*this).turboshaft_graph_, op);
                    if !first {
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
                    }
                    first = false;
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"id\":".as_ptr()),
                            index.id(),
                        ),
                        c",".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"title\":\"".as_ptr()),
                            OpcodeName((*op).opcode),
                        ),
                        c"\",".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"block_id\":".as_ptr()),
                            Block::index(block).id(),
                        ),
                        c",".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_OpEffects(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"op_effects\":\"".as_ptr()),
                            Operation::Effects(op),
                        ),
                        c"\"".as_ptr(),
                    );
                    if !(*this).origins_.is_null() {
                        let mut origin = NodeOriginTable::GetNodeOrigin((*this).origins_, index.id());
                        if NodeOrigin::IsKnown(&raw mut origin) {
                            op_shl_NodeOriginAsJSON_ref(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c", \"origin\":".as_ptr()),
                                &crate::src::compiler::turbofan_graph_visualizer::AsJSON(&raw const origin),
                            );
                        }
                    }
                    let position = *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_const_67144(
                        Graph::source_positions_const((*this).turboshaft_graph_),
                        index,
                    );
                    if position.IsKnown() {
                        op_shl_SourcePositionAsJSON_ref(
                            op_shl_char_traits_i8_i8_ptr((*this).os_, c", \"sourcePosition\":".as_ptr()),
                            &AsJSON_SourcePosition_ref(&raw const position),
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"}".as_ptr());
                    Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_2);
                }
            }
            DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn PrintEdges(this: *mut Self) {
        let mut first = true;
        let range_1 = Graph::blocks_const((*this).turboshaft_graph_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while !begin_1.op_eq(end_1) {
            'next: {
                let block = begin_1.op_deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !Block::IsComplete(block) {
                    break 'next;
                }
                let range_2 = Graph::operations_const((*this).turboshaft_graph_, block);
                let mut begin_2 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_2);
                let end_2 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    {
                        let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_2);
                        let target_id = Graph::Index((*this).turboshaft_graph_, op).id() as i32;
                        rt::local!(inputs, base_SmallVector_fb147<OpIndex, 32>);
                        <base_SmallVector_fb147<OpIndex, 32>>::base_ctor_T_T_5ce51::<{ base_kInlineSize_ac348 }>(
                            inputs,
                            __Cr_span_af3c9::<OpIndex, *const OpIndex>::__Cr_new_T_465_dbea9(Operation::inputs(op)),
                            rt::zeroed!(allocator<OpIndex>),
                        );
                        let _inputs = rt::guard(inputs);
                        // Reorder the inputs to correspond to the order used in constructor and
                        // assembler functions.
                        let store = Operation::turboshaft_TryCast_const_1024_c504d::<
                            StoreOp,
                            { OperationT::<StoreOp>::turboshaft_opcode_41cbd },
                        >(op);
                        if !store.is_null() {
                            if StoreOp::index(store).base.valid() {
                                {
                                    let mut t_2 = rt::room!([OpIndex; 3]);
                                    rt::temp!(t_1, base_SmallVector_fb147<OpIndex, 32>);
                                    <base_SmallVector_fb147<OpIndex, 32>>::base_ctor_T_T_d881b::<
                                        { base_kInlineSize_ac348 },
                                    >(
                                        t_1.p(),
                                        initializer_list::<OpIndex> {
                                            __begin_: {
                                                t_2 = [
                                                    StoreOp::base(store),
                                                    StoreOp::index(store).value_or_invalid(),
                                                    StoreOp::value(store),
                                                ];
                                                &raw const t_2
                                            } as *const OpIndex,
                                            __size_: 3,
                                        },
                                        rt::zeroed!(allocator<OpIndex>),
                                    );
                                    <base_SmallVector_fb147<OpIndex, 32>>::base_op_assign_T_50da1::<
                                        { base_kInlineSize_ac348 },
                                    >(inputs, t_1.live());
                                }
                            }
                        }
                        for input in rt::values(
                            <base_SmallVector_fb147<OpIndex, 32>>::begin(inputs),
                            <base_SmallVector_fb147<OpIndex, 32>>::end(inputs),
                        ) {
                            if !first {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
                            }
                            first = false;
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"source\":".as_ptr()),
                                    input.id(),
                                ),
                                c",".as_ptr(),
                            );
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"target\":".as_ptr()),
                                    target_id,
                                ),
                                c"}".as_ptr(),
                            );
                        }
                    }
                    Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_2);
                }
            }
            DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn PrintBlocks(this: *mut Self) {
        let mut first_block = true;
        let range_1 = Graph::blocks_const((*this).turboshaft_graph_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while !begin_1.op_eq(end_1) {
            let block = begin_1.op_deref();
            if !first_block {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c",\n".as_ptr());
            }
            first_block = false;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"{\"id\":".as_ptr()),
                    Block::index(block).id(),
                ),
                c",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                crate::src::compiler::turboshaft::graph::op_shl(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"type\":\"".as_ptr()),
                    &Block::kind(block),
                ),
                c"\",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\"predecessors\":[".as_ptr());
            let mut first_predecessor = true;
            {
                let mut range_2 = rt::room!(base_SmallVector_fb147<*mut Block, 8>);
                Block::Predecessors(&raw mut range_2, block);
                let _range_2 = rt::guard(&raw mut range_2);
                for at_2 in rt::each(
                    <base_SmallVector_fb147<*mut Block, 8>>::begin(&raw mut range_2),
                    <base_SmallVector_fb147<*mut Block, 8>>::end(&raw mut range_2),
                ) {
                    let pred = *at_2 as *const Block;
                    if !first_predecessor {
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c", ".as_ptr());
                    }
                    first_predecessor = false;
                    ostream::op_shl_u32((*this).os_, Block::index(pred).id());
                }
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"]}".as_ptr());
            DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
        }
    }
}

pub unsafe fn op_shl(os: *mut ostream, ad: *const TurboshaftGraphAsJSON) -> *mut ostream {
    rt::local!(writer, JSONTurboshaftGraphWriter);
    JSONTurboshaftGraphWriter::ctor(writer, os, (*ad).turboshaft_graph, (*ad).origins, (*ad).temp_zone);
    JSONTurboshaftGraphWriter::Print(writer);
    os
}

pub unsafe fn PrintTurboshaftCustomDataPerOperation(
    stream: *mut ofstream,
    data_name: *const i8,
    graph: *const Graph,
    printer: *mut __Cr_function_fn_6139c,
) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(stream as *mut ostream, c"{\"name\":\"".as_ptr()),
            data_name,
        ),
        c"\", \"type\":\"turboshaft_custom_data\", \"data_target\":\"operations\", \"data\":[".as_ptr(),
    );
    let mut first = true;
    let range_1 = Graph::AllOperationIndices(graph);
    let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
    let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
    while begin_1.op_ne(end_1) {
        {
            let index = begin_1.op_deref();
            rt::local!(sstream, stringstream);
            stringstream::ctor(sstream);
            let _sstream = rt::guard(sstream);
            if __Cr_function_fn_6139c::call_ostream_ref(
                printer,
                (sstream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                graph,
                index,
            ) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            stream as *mut ostream,
                                            if first { c"\n".as_ptr() } else { c",\n".as_ptr() },
                                        ),
                                        c"{\"key\":".as_ptr(),
                                    ),
                                    index.id(),
                                ),
                                c", \"value\":\"".as_ptr(),
                            ),
                            {
                                stringstream::str__const(t_1.p(), sstream);
                                t_1.live()
                            },
                        ),
                        c"\"}".as_ptr(),
                    );
                }
                first = false;
            }
        }
        Graph_OpIndexIterator::op_inc(&raw mut begin_1);
    }
    op_shl_char_traits_i8_i8_ptr(stream as *mut ostream, c"]},\n".as_ptr());
}

pub unsafe fn PrintTurboshaftCustomDataPerBlock(
    stream: *mut ofstream,
    data_name: *const i8,
    graph: *const Graph,
    printer: *mut __Cr_function_fn_bda26,
) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(stream as *mut ostream, c"{\"name\":\"".as_ptr()),
            data_name,
        ),
        c"\", \"type\":\"turboshaft_custom_data\", \"data_target\":\"blocks\", \"data\":[".as_ptr(),
    );
    let mut first = true;
    let range_1 = Graph::blocks_const(graph);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while !begin_1.op_eq(end_1) {
        {
            let block = begin_1.op_deref();
            rt::local!(sstream, stringstream);
            stringstream::ctor(sstream);
            let _sstream = rt::guard(sstream);
            let index = Block::index(block);
            if __Cr_function_fn_bda26::call_ostream_ref(
                printer,
                (sstream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                graph,
                index,
            ) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            stream as *mut ostream,
                                            if first { c"\n".as_ptr() } else { c",\n".as_ptr() },
                                        ),
                                        c"{\"key\":".as_ptr(),
                                    ),
                                    index.id(),
                                ),
                                c", \"value\":\"".as_ptr(),
                            ),
                            {
                                stringstream::str__const(t_1.p(), sstream);
                                t_1.live()
                            },
                        ),
                        c"\"}".as_ptr(),
                    );
                }
                first = false;
            }
        }
        DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
    }
    op_shl_char_traits_i8_i8_ptr(stream as *mut ostream, c"]},\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftGraphAsJSON {
    pub turboshaft_graph: *const Graph,
    pub origins: *mut NodeOriginTable,
    pub temp_zone: *mut Zone,
}

#[inline(always)]
pub unsafe fn AsJSON(
    graph: *const Graph,
    origins: *mut NodeOriginTable,
    temp_zone: *mut Zone,
) -> TurboshaftGraphAsJSON {
    TurboshaftGraphAsJSON { turboshaft_graph: graph, origins, temp_zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTurboshaftGraphWriter {
    pub os_: *mut ostream,
    pub zone_: *mut Zone,
    pub turboshaft_graph_: *const Graph,
    pub origins_: *mut NodeOriginTable,
}
