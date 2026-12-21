// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-visualizer.cc, src/compiler/turboshaft/graph-visualizer.h

use crate::lib::fstream::ofstream;
use crate::lib::functional::function_8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::small_vector::SmallVector;
use crate::src::compiler::turbofan_graph_visualizer;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turbofan_graph_visualizer::{
    as_json_node_origin, print_node_origin_as_json, print_source_position_as_json,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, print_block_kind};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{OperationT, StoreOp, opcode_name, print_op_effects};
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftGraphAsJSON {
    pub turboshaft_graph: Ptr<Graph>,
    pub origins: Ptr<NodeOriginTable>,
    pub temp_zone: Ptr<Zone>,
}

#[inline(always)]
pub unsafe fn as_json(graph: Ptr<Graph>, origins: Ptr<NodeOriginTable>, temp_zone: Ptr<Zone>) -> TurboshaftGraphAsJSON {
    TurboshaftGraphAsJSON { turboshaft_graph: graph, origins, temp_zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTurboshaftGraphWriter {
    pub os: Ptr<ostream>,
    pub zone: Ptr<Zone>,
    pub turboshaft_graph: Ptr<Graph>,
    pub origins: Ptr<NodeOriginTable>,
}

impl JSONTurboshaftGraphWriter {
    pub unsafe fn construct(
        &self,
        os: Ptr<ostream>,
        turboshaft_graph: Ptr<Graph>,
        origins: Ptr<NodeOriginTable>,
        zone: Ptr<Zone>,
    ) {
        self.m().os = os;
        self.m().zone = zone;
        self.m().turboshaft_graph = turboshaft_graph;
        self.m().origins = origins;
    }

    pub unsafe fn print(&self) {
        print_str(self.os, c"{\n\"nodes\":[".p());
        self.print_nodes();
        print_str(self.os, c"\n],\n\"edges\":[".p());
        self.print_edges();
        print_str(self.os, c"\n],\n\"blocks\":[".p());
        self.print_blocks();
        print_str(self.os, c"\n]}".p());
    }

    pub unsafe fn print_nodes(&self) {
        let mut first = true;
        let range = self.turboshaft_graph.blocks();
        let begin = range.begin_2();
        let end = range.end_2();
        while !begin.eq(end) {
            'next: {
                let block = begin.deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !block.is_complete() {
                    break 'next;
                }
                let range_2 = self.turboshaft_graph.operations(block);
                let begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while begin_2.ne(end_2) {
                    let op = begin_2.deref_const();
                    let index = self.turboshaft_graph.index(op);
                    if !first {
                        print_str(self.os, c",\n".p());
                    }
                    first = false;
                    print_str(print_str(self.os, c"{\"id\":".p()).shl_u32(index.id()), c",".p());
                    print_str(print_str(print_str(self.os, c"\"title\":\"".p()), opcode_name(op.opcode)), c"\",".p());
                    print_str(print_str(self.os, c"\"block_id\":".p()).shl_u32(block.index().id()), c",".p());
                    print_str(print_op_effects(print_str(self.os, c"\"op_effects\":\"".p()), op.effects()), c"\"".p());
                    if !self.origins.is_null() {
                        let origin = self.origins.get_node_origin_u32(index.id());
                        if origin.is_known() {
                            print_node_origin_as_json(
                                print_str(self.os, c", \"origin\":".p()),
                                Ptr::to(&mut as_json_node_origin(origin.p())),
                            );
                        }
                    }
                    let position = *self.turboshaft_graph.source_positions().index(index);
                    if position.is_known() {
                        print_source_position_as_json(
                            print_str(self.os, c", \"sourcePosition\":".p()),
                            Ptr::to(&mut turbofan_graph_visualizer::as_json(position.p())),
                        );
                    }
                    print_str(self.os, c"}".p());
                    begin_2.inc();
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn print_edges(&self) {
        let mut first = true;
        let range = self.turboshaft_graph.blocks();
        let begin = range.begin_2();
        let end = range.end_2();
        while !begin.eq(end) {
            'next: {
                let block = begin.deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !block.is_complete() {
                    break 'next;
                }
                let range_2 = self.turboshaft_graph.operations(block);
                let begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while begin_2.ne(end_2) {
                    {
                        let op = begin_2.deref_const();
                        let target_id = self.turboshaft_graph.index(op).id() as i32;
                        rt::object!(SmallVector<OpIndex, 32>, inputs = <SmallVector<OpIndex, 32>>::construct_with_init_span_span::<{ INLINE_SIZE_32 }>(span::from_value(op.inputs()), rt::zeroed!(allocator<OpIndex>)));
                        // Reorder the inputs to correspond to the order used in constructor and
                        // assembler functions.
                        let store = op.try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>();
                        if !store.is_null() {
                            if store.index().valid() {
                                rt::dcheck!(store.input_count == 3);
                                let mut t = rt::room!([OpIndex; 3]);
                                rt::object!(SmallVector<OpIndex, 32>, t_2 = <SmallVector<OpIndex, 32>>::construct_with_init::<{ INLINE_SIZE_32 }>(initializer_list::<OpIndex>::of({
                                    t = [store.base(), store.index().value_or_invalid(), store.value()];
                                    t.p().raw()
                                }), rt::zeroed!(allocator<OpIndex>)));
                                inputs.assign_move_small_vector_move::<{ INLINE_SIZE_32 }>(t_2);
                            }
                        }
                        for input in rt::values(inputs.begin_mut(), inputs.end_mut()) {
                            if !first {
                                print_str(self.os, c",\n".p());
                            }
                            first = false;
                            print_str(print_str(self.os, c"{\"source\":".p()).shl_u32(input.id()), c",".p());
                            print_str(print_str(self.os, c"\"target\":".p()).shl_i32(target_id), c"}".p());
                        }
                    }
                    begin_2.inc();
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn print_blocks(&self) {
        let mut first_block = true;
        let range = self.turboshaft_graph.blocks();
        let begin = range.begin_2();
        let end = range.end_2();
        while !begin.eq(end) {
            let block = begin.deref();
            if !first_block {
                print_str(self.os, c",\n".p());
            }
            first_block = false;
            print_str(print_str(self.os, c"{\"id\":".p()).shl_u32(block.index().id()), c",".p());
            print_str(print_block_kind(print_str(self.os, c"\"type\":\"".p()), Ptr::to(&mut block.kind())), c"\",".p());
            print_str(self.os, c"\"predecessors\":[".p());
            let mut first_predecessor = true;
            {
                rt::object!(SmallVector<Ptr<Block>, 8>, mut range_2 = block.predecessors());
                for at_2 in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                    let pred = *at_2;
                    if !first_predecessor {
                        print_str(self.os, c", ".p());
                    }
                    first_predecessor = false;
                    self.os.shl_u32(pred.index().id());
                }
            }
            print_str(self.os, c"]}".p());
            begin.inc();
        }
    }
}

pub unsafe fn print_turboshaft_graph_as_json(os: Ptr<ostream>, ad: Ptr<TurboshaftGraphAsJSON>) -> Ptr<ostream> {
    rt::local!(writer = JSONTurboshaftGraphWriter::construct(os, ad.turboshaft_graph, ad.origins, ad.temp_zone));
    writer.print();
    os
}

pub unsafe fn print_turboshaft_custom_data_per_operation(
    stream: Ptr<ofstream>,
    data_name: Ptr<i8>,
    graph: Ptr<Graph>,
    printer: Ptr<function_8<*mut ostream, *const Graph, *mut OpIndex>>,
) {
    // DCHECK(printer);
    print_str(
        print_str(print_str(stream.cast(), c"{\"name\":\"".p()), data_name),
        c"\", \"type\":\"turboshaft_custom_data\", \"data_target\":\"operations\", \"data\":[".p(),
    );
    let mut first = true;
    let range = graph.all_operation_indices();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        {
            let index = begin.deref();
            rt::object!(sstream = stringstream::construct());
            if printer.call(sstream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), graph, index) {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_str(
                                    print_str(stream.cast(), if first { c"\n".p() } else { c",\n".p() }),
                                    c"{\"key\":".p(),
                                )
                                .shl_u32(index.id()),
                                c", \"value\":\"".p(),
                            ),
                            {
                                sstream.str(t.p());
                                t.live()
                            },
                        ),
                        c"\"}".p(),
                    );
                }
                first = false;
            }
        }
        begin.inc();
    }
    print_str(stream.cast(), c"]},\n".p());
}

pub unsafe fn print_turboshaft_custom_data_per_block(
    stream: Ptr<ofstream>,
    data_name: Ptr<i8>,
    graph: Ptr<Graph>,
    printer: Ptr<function_8<*mut ostream, *const Graph, *mut BlockIndex>>,
) {
    // DCHECK(printer);
    print_str(
        print_str(print_str(stream.cast(), c"{\"name\":\"".p()), data_name),
        c"\", \"type\":\"turboshaft_custom_data\", \"data_target\":\"blocks\", \"data\":[".p(),
    );
    let mut first = true;
    let range = graph.blocks();
    let begin = range.begin_2();
    let end = range.end_2();
    while !begin.eq(end) {
        {
            let block = begin.deref();
            rt::object!(sstream = stringstream::construct());
            let index = block.index();
            if printer.call(sstream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), graph, index) {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_str(
                                    print_str(stream.cast(), if first { c"\n".p() } else { c",\n".p() }),
                                    c"{\"key\":".p(),
                                )
                                .shl_u32(index.id()),
                                c", \"value\":\"".p(),
                            ),
                            {
                                sstream.str(t.p());
                                t.live()
                            },
                        ),
                        c"\"}".p(),
                    );
                }
                first = false;
            }
        }
        begin.inc();
    }
    print_str(stream.cast(), c"]},\n".p());
}
