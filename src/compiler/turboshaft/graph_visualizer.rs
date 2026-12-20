// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-visualizer.cc, src/compiler/turboshaft/graph-visualizer.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::fstream::ofstream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::small_vector::{SmallVector_Block_ptr_8, SmallVector_OpIndex_32};
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turbofan_graph_visualizer::{
    AsJSON_SourcePosition_ref, op_shl_NodeOriginAsJSON_ref, op_shl_SourcePositionAsJSON_ref,
};
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OpIndexIterator, Graph_OperationIterator_const_Operation_const_Graph,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{OpcodeName, Operation, StoreOp, op_shl_OpEffects};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable_SourcePosition;
use crate::src::copies::base::iterator::{
    DerefPtrIterator_const_Block, iterator_range_OpIndexIterator, iterator_range_b68d,
};
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_6139c, __Cr_function_fn_bda26};
use crate::src::copies::lib::__memory::allocator::allocator_OpIndex;
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::copies::lib::span::span_const_OpIndex;
use crate::src::zone::zone::Zone;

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
        let mut first: bool = true;
        let range_1 = Graph::blocks_const((*this).turboshaft_graph_);
        let mut begin_1: DerefPtrIterator_const_Block = range_1.begin();
        let end_1: DerefPtrIterator_const_Block = range_1.end();
        while !begin_1.op_eq(end_1) {
            'next: {
                let block: *const Block = begin_1.op_deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !Block::IsComplete(block) {
                    break 'next;
                }
                let range_2 = Graph::operations_const((*this).turboshaft_graph_, block);
                let mut begin_2 = iterator_range_b68d::begin(&raw const range_2);
                let end_2 = iterator_range_b68d::end(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    let op: *const Operation =
                        Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_2);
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
                    let position = *GrowingOpIndexSidetable_SourcePosition::op_index_const(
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
                    Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_2);
                }
            }
            DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn PrintEdges(this: *mut Self) {
        let mut first: bool = true;
        let range_1 = Graph::blocks_const((*this).turboshaft_graph_);
        let mut begin_1: DerefPtrIterator_const_Block = range_1.begin();
        let end_1: DerefPtrIterator_const_Block = range_1.end();
        while !begin_1.op_eq(end_1) {
            'next: {
                let block: *const Block = begin_1.op_deref();
                // Skip incomplete blocks. This can happen e.g. if a phase bails out early.
                if !Block::IsComplete(block) {
                    break 'next;
                }
                let range_2 = Graph::operations_const((*this).turboshaft_graph_, block);
                let mut begin_2 = iterator_range_b68d::begin(&raw const range_2);
                let end_2 = iterator_range_b68d::end(&raw const range_2);
                while begin_2.op_ne(end_2) {
                    {
                        let op: *const Operation =
                            Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_2);
                        let target_id = Graph::Index((*this).turboshaft_graph_, op).id() as i32;
                        rt::large!(inputs, SmallVector_OpIndex_32);
                        SmallVector_OpIndex_32::ctor_span_const_OpIndex(
                            inputs,
                            span_const_OpIndex::new_Vector_const_OpIndex(Operation::inputs(op)),
                            rt::zeroed!(allocator_OpIndex),
                        );
                        let _inputs = rt::guard(inputs);
                        // Reorder the inputs to correspond to the order used in constructor and
                        // assembler functions.
                        let store = Operation::TryCast_StoreOp_const(op);
                        if !store.is_null() {
                            if StoreOp::index(store).base.valid() {
                                {
                                    let mut t_2 = rt::room!([OpIndex; 3]);
                                    rt::large_temp!(t_1, SmallVector_OpIndex_32);
                                    SmallVector_OpIndex_32::ctor_initializer_list_OpIndex(
                                        t_1.p(),
                                        initializer_list_OpIndex {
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
                                        rt::zeroed!(allocator_OpIndex),
                                    );
                                    SmallVector_OpIndex_32::base_op_assign_SmallVector_OpIndex_32_ref_43038(
                                        inputs,
                                        t_1.live(),
                                    )
                                };
                            }
                        }
                        for input in
                            rt::values(SmallVector_OpIndex_32::begin(inputs), SmallVector_OpIndex_32::end(inputs))
                        {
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
                    Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_2);
                }
            }
            DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn PrintBlocks(this: *mut Self) {
        let mut first_block: bool = true;
        let range_1 = Graph::blocks_const((*this).turboshaft_graph_);
        let mut begin_1: DerefPtrIterator_const_Block = range_1.begin();
        let end_1: DerefPtrIterator_const_Block = range_1.end();
        while !begin_1.op_eq(end_1) {
            let block: *const Block = begin_1.op_deref();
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
            let mut first_predecessor: bool = true;
            {
                rt::large!(range_2, SmallVector_Block_ptr_8);
                Block::Predecessors(range_2, block);
                let ___range4 = rt::guard(range_2);
                for at_2 in rt::each(SmallVector_Block_ptr_8::begin(range_2), SmallVector_Block_ptr_8::end(range_2)) {
                    let pred = *at_2 as *const Block;
                    if !first_predecessor {
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c", ".as_ptr());
                    }
                    first_predecessor = false;
                    ostream::op_shl_u32((*this).os_, Block::index(pred).id());
                }
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"]}".as_ptr());
            DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
        }
    }
}

pub unsafe fn op_shl(os: *mut ostream, ad: *const TurboshaftGraphAsJSON) -> *mut ostream {
    let mut writer = rt::room!(JSONTurboshaftGraphWriter);
    JSONTurboshaftGraphWriter::ctor(&raw mut writer, os, (*ad).turboshaft_graph, (*ad).origins, (*ad).temp_zone);
    JSONTurboshaftGraphWriter::Print(&raw mut writer);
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
    let mut first: bool = true;
    let range_1 = Graph::AllOperationIndices(graph);
    let mut begin_1 = iterator_range_OpIndexIterator::begin(&raw const range_1);
    let end_1 = iterator_range_OpIndexIterator::end(&raw const range_1);
    while begin_1.op_ne(end_1) {
        {
            let index: OpIndex = begin_1.op_deref();
            rt::large!(sstream, stringstream);
            stringstream::ctor(sstream);
            let _sstream = rt::guard(sstream);
            if __Cr_function_fn_6139c::call(printer, (sstream as *mut u8).add(16) as *mut ostream, graph, index) {
                {
                    rt::temp!(t_1, string);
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
                    )
                };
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
    let mut first: bool = true;
    let range_1 = Graph::blocks_const(graph);
    let mut begin_1: DerefPtrIterator_const_Block = range_1.begin();
    let end_1: DerefPtrIterator_const_Block = range_1.end();
    while !begin_1.op_eq(end_1) {
        {
            let block: *const Block = begin_1.op_deref();
            rt::large!(sstream, stringstream);
            stringstream::ctor(sstream);
            let _sstream = rt::guard(sstream);
            let index = Block::index(block);
            if __Cr_function_fn_bda26::call(printer, (sstream as *mut u8).add(16) as *mut ostream, graph, index) {
                {
                    rt::temp!(t_1, string);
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
                    )
                };
                first = false;
            }
        }
        DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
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
