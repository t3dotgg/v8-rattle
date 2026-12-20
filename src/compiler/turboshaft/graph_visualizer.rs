// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-visualizer.cc, src/compiler/turboshaft/graph-visualizer.h

use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::{function_12, function_13};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::turbofan_graph_visualizer;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turbofan_graph_visualizer::{
    as_json_node_origin, print_node_origin_as_json, print_source_position_as_json,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator, OperationIterator, print_block_kind};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Operation, OperationT, StoreOp, opcode_name, print_op_effects};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::zone::zone::Zone;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftGraphAsJSON {
    pub turboshaft_graph: *const Graph,
    pub origins: *mut NodeOriginTable,
    pub temp_zone: *mut Zone,
}

#[inline(always)]
pub unsafe fn as_json(
    graph: *const Graph,
    origins: *mut NodeOriginTable,
    temp_zone: *mut Zone,
) -> TurboshaftGraphAsJSON {
    TurboshaftGraphAsJSON { turboshaft_graph: graph, origins, temp_zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTurboshaftGraphWriter {
    pub os: *mut basic_ostream,
    pub zone: *mut Zone,
    pub turboshaft_graph: *const Graph,
    pub origins: *mut NodeOriginTable,
}

impl JSONTurboshaftGraphWriter {
    pub unsafe fn construct(
        this: *mut Self,
        os: *mut basic_ostream,
        turboshaft_graph: *const Graph,
        origins: *mut NodeOriginTable,
        zone: *mut Zone,
    ) {
        (*this).os = os;
        (*this).zone = zone;
        (*this).turboshaft_graph = turboshaft_graph;
        (*this).origins = origins;
    }

    pub unsafe fn print(this: *mut Self) {
        print_str((*this).os, c"{\n\"nodes\":[".as_ptr());
        Self::print_nodes(this);
        print_str((*this).os, c"\n],\n\"edges\":[".as_ptr());
        Self::print_edges(this);
        print_str((*this).os, c"\n],\n\"blocks\":[".as_ptr());
        Self::print_blocks(this);
        print_str((*this).os, c"\n]}".as_ptr());
    }

    pub unsafe fn print_nodes(this: *mut Self) {
        let mut first = true;
        let range = Graph::blocks_const((*this).turboshaft_graph);
        let mut begin = range.begin();
        let end = range.end();
        while !begin.eq(end) {
            'next: {
                let block = begin.deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !Block::is_complete(block) {
                    break 'next;
                }
                let range_2 = Graph::operations_const((*this).turboshaft_graph, block);
                let mut begin_2 = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range_2);
                let end_2 = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range_2);
                while begin_2.ne(end_2) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin_2);
                    let index = Graph::index((*this).turboshaft_graph, op);
                    if !first {
                        print_str((*this).os, c",\n".as_ptr());
                    }
                    first = false;
                    print_str(
                        basic_ostream::shl_u32(print_str((*this).os, c"{\"id\":".as_ptr()), index.id()),
                        c",".as_ptr(),
                    );
                    print_str(
                        print_str(print_str((*this).os, c"\"title\":\"".as_ptr()), opcode_name((*op).opcode)),
                        c"\",".as_ptr(),
                    );
                    print_str(
                        basic_ostream::shl_u32(
                            print_str((*this).os, c"\"block_id\":".as_ptr()),
                            Block::index(block).id(),
                        ),
                        c",".as_ptr(),
                    );
                    print_str(
                        print_op_effects(print_str((*this).os, c"\"op_effects\":\"".as_ptr()), Operation::effects(op)),
                        c"\"".as_ptr(),
                    );
                    if !(*this).origins.is_null() {
                        let mut origin = NodeOriginTable::get_node_origin_u32((*this).origins, index.id());
                        if NodeOrigin::is_known(&raw mut origin) {
                            print_node_origin_as_json(
                                print_str((*this).os, c", \"origin\":".as_ptr()),
                                &as_json_node_origin(&raw const origin),
                            );
                        }
                    }
                    let position = *GrowingOpIndexSidetable::<SourcePosition>::index_const(
                        Graph::source_positions((*this).turboshaft_graph),
                        index,
                    );
                    if position.is_known() {
                        print_source_position_as_json(
                            print_str((*this).os, c", \"sourcePosition\":".as_ptr()),
                            &turbofan_graph_visualizer::as_json(&raw const position),
                        );
                    }
                    print_str((*this).os, c"}".as_ptr());
                    OperationIterator::<*const Graph>::inc(&raw mut begin_2);
                }
            }
            DerefPtrIterator::<*const Block>::inc(&raw mut begin);
        }
    }

    pub unsafe fn print_edges(this: *mut Self) {
        let mut first = true;
        let range = Graph::blocks_const((*this).turboshaft_graph);
        let mut begin = range.begin();
        let end = range.end();
        while !begin.eq(end) {
            'next: {
                let block = begin.deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !Block::is_complete(block) {
                    break 'next;
                }
                let range_2 = Graph::operations_const((*this).turboshaft_graph, block);
                let mut begin_2 = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range_2);
                let end_2 = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range_2);
                while begin_2.ne(end_2) {
                    {
                        let op = OperationIterator::<*const Graph>::deref(&raw mut begin_2);
                        let target_id = Graph::index((*this).turboshaft_graph, op).id() as i32;
                        rt::object!(SmallVector<OpIndex, 32>, inputs = <SmallVector<OpIndex, 32>>::construct_with_init_span::<{ INLINE_SIZE_32 }>(span::<OpIndex, *const OpIndex>::from_r_2(Operation::inputs(op)), rt::zeroed!(allocator<OpIndex>)));
                        // Reorder the inputs to correspond to the order used in constructor and
                        // assembler functions.
                        let store = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(op);
                        if !store.is_null() {
                            if StoreOp::index(store).base.valid() {
                                {
                                    let mut t = rt::room!([OpIndex; 3]);
                                    rt::temp!(t_2, SmallVector<OpIndex, 32>);
                                    <SmallVector<OpIndex, 32>>::construct_with_init::<{ INLINE_SIZE_32 }>(
                                        t_2.p(),
                                        initializer_list::<OpIndex> {
                                            __begin: {
                                                t = [
                                                    StoreOp::base(store),
                                                    StoreOp::index(store).value_or_invalid(),
                                                    StoreOp::value(store),
                                                ];
                                                &raw const t
                                            } as *const OpIndex,
                                            __size: 3,
                                        },
                                        rt::zeroed!(allocator<OpIndex>),
                                    );
                                    <SmallVector<OpIndex, 32>>::assign_move_small_vector_move::<{ INLINE_SIZE_32 }>(
                                        inputs,
                                        t_2.live(),
                                    );
                                }
                            }
                        }
                        for input in rt::values(
                            <SmallVector<OpIndex, 32>>::begin(inputs),
                            <SmallVector<OpIndex, 32>>::end(inputs),
                        ) {
                            if !first {
                                print_str((*this).os, c",\n".as_ptr());
                            }
                            first = false;
                            print_str(
                                basic_ostream::shl_u32(print_str((*this).os, c"{\"source\":".as_ptr()), input.id()),
                                c",".as_ptr(),
                            );
                            print_str(
                                basic_ostream::shl_i32(print_str((*this).os, c"\"target\":".as_ptr()), target_id),
                                c"}".as_ptr(),
                            );
                        }
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin_2);
                }
            }
            DerefPtrIterator::<*const Block>::inc(&raw mut begin);
        }
    }

    pub unsafe fn print_blocks(this: *mut Self) {
        let mut first_block = true;
        let range = Graph::blocks_const((*this).turboshaft_graph);
        let mut begin = range.begin();
        let end = range.end();
        while !begin.eq(end) {
            let block = begin.deref();
            if !first_block {
                print_str((*this).os, c",\n".as_ptr());
            }
            first_block = false;
            print_str(
                basic_ostream::shl_u32(print_str((*this).os, c"{\"id\":".as_ptr()), Block::index(block).id()),
                c",".as_ptr(),
            );
            print_str(
                print_block_kind(print_str((*this).os, c"\"type\":\"".as_ptr()), &Block::kind(block)),
                c"\",".as_ptr(),
            );
            print_str((*this).os, c"\"predecessors\":[".as_ptr());
            let mut first_predecessor = true;
            {
                let mut range_2 = rt::room!(SmallVector<*mut Block, 8>);
                Block::predecessors(&raw mut range_2, block);
                let _range = rt::guard(&raw mut range_2);
                for at_2 in rt::each(
                    <SmallVector<*mut Block, 8>>::begin(&raw mut range_2),
                    <SmallVector<*mut Block, 8>>::end(&raw mut range_2),
                ) {
                    let pred = *at_2 as *const Block;
                    if !first_predecessor {
                        print_str((*this).os, c", ".as_ptr());
                    }
                    first_predecessor = false;
                    basic_ostream::shl_u32((*this).os, Block::index(pred).id());
                }
            }
            print_str((*this).os, c"]}".as_ptr());
            DerefPtrIterator::<*const Block>::inc(&raw mut begin);
        }
    }
}

pub unsafe fn print_turboshaft_graph_as_json(
    os: *mut basic_ostream,
    ad: *const TurboshaftGraphAsJSON,
) -> *mut basic_ostream {
    rt::local!(
        writer = JSONTurboshaftGraphWriter::construct(os, (*ad).turboshaft_graph, (*ad).origins, (*ad).temp_zone)
    );
    JSONTurboshaftGraphWriter::print(writer);
    os
}

pub unsafe fn print_turboshaft_custom_data_per_operation(
    stream: *mut basic_ofstream,
    data_name: *const i8,
    graph: *const Graph,
    printer: *mut function_13,
) {
    print_str(
        print_str(print_str(stream as *mut basic_ostream, c"{\"name\":\"".as_ptr()), data_name),
        c"\", \"type\":\"turboshaft_custom_data\", \"data_target\":\"operations\", \"data\":[".as_ptr(),
    );
    let mut first = true;
    let range = Graph::all_operation_indices(graph);
    let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
    let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
    while begin.ne(end) {
        {
            let index = begin.deref();
            rt::object!(sstream = basic_stringstream::construct());
            if function_13::call_ostream(
                printer,
                (sstream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                graph,
                index,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        print_str(
                                            stream as *mut basic_ostream,
                                            if first { c"\n".as_ptr() } else { c",\n".as_ptr() },
                                        ),
                                        c"{\"key\":".as_ptr(),
                                    ),
                                    index.id(),
                                ),
                                c", \"value\":\"".as_ptr(),
                            ),
                            {
                                basic_stringstream::str(t.p(), sstream);
                                t.live()
                            },
                        ),
                        c"\"}".as_ptr(),
                    );
                }
                first = false;
            }
        }
        OpIndexIterator::inc(&raw mut begin);
    }
    print_str(stream as *mut basic_ostream, c"]},\n".as_ptr());
}

pub unsafe fn print_turboshaft_custom_data_per_block(
    stream: *mut basic_ofstream,
    data_name: *const i8,
    graph: *const Graph,
    printer: *mut function_12,
) {
    print_str(
        print_str(print_str(stream as *mut basic_ostream, c"{\"name\":\"".as_ptr()), data_name),
        c"\", \"type\":\"turboshaft_custom_data\", \"data_target\":\"blocks\", \"data\":[".as_ptr(),
    );
    let mut first = true;
    let range = Graph::blocks_const(graph);
    let mut begin = range.begin();
    let end = range.end();
    while !begin.eq(end) {
        {
            let block = begin.deref();
            rt::object!(sstream = basic_stringstream::construct());
            let index = Block::index(block);
            if function_12::call_ostream(
                printer,
                (sstream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                graph,
                index,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        print_str(
                                            stream as *mut basic_ostream,
                                            if first { c"\n".as_ptr() } else { c",\n".as_ptr() },
                                        ),
                                        c"{\"key\":".as_ptr(),
                                    ),
                                    index.id(),
                                ),
                                c", \"value\":\"".as_ptr(),
                            ),
                            {
                                basic_stringstream::str(t.p(), sstream);
                                t.live()
                            },
                        ),
                        c"\"}".as_ptr(),
                    );
                }
                first = false;
            }
        }
        DerefPtrIterator::<*const Block>::inc(&raw mut begin);
    }
    print_str(stream as *mut basic_ostream, c"]},\n".as_ptr());
}
