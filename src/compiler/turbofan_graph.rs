// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph.cc, src/compiler/turbofan-graph.h

use crate::lib::__utility::empty::__empty;
use crate::src::codegen::tnode::{
    SloppyTNode_Int32T, SloppyTNode_Uint32T, SloppyTNode_Uint64T, SloppyTNode_Word32T, TNode_BoolT, TNode_Boolean,
    TNode_Context, TNode_False, TNode_FixedArray, TNode_FixedArrayBase, TNode_HeapObject, TNode_Hole,
    TNode_InstructionStream, TNode_JSArray, TNode_JSFunction, TNode_Map, TNode_Null, TNode_Number, TNode_Object,
    TNode_Smi, TNode_String_, TNode_True, TNode_Uint8T, TNode_UintPtrT, TNode_Undefined, TNode_UntaggedT,
    TNode_Word32T,
};
use crate::src::compiler::common_operator::{FrameState, StartNode};
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::copies::lib::__algorithm::find::find_3557;
use crate::src::copies::lib::__ostream::basic_ostream::op_shl_StdoutStream_AsRPO_0;
use crate::src::copies::lib::array::{
    array_Node_ptr_0, array_Node_ptr_1, array_Node_ptr_10, array_Node_ptr_11, array_Node_ptr_2, array_Node_ptr_3,
    array_Node_ptr_4, array_Node_ptr_5, array_Node_ptr_6, array_Node_ptr_7, array_Node_ptr_8, array_Node_ptr_9,
};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneVector_GraphDecorator_ptr, internal_ZoneVector_Node_ptr_45226};

impl TFGraph {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).start_ = std::ptr::null_mut::<Node>();
        (*this).end_ = std::ptr::null_mut::<Node>();
        (*this).mark_max_ = 0;
        (*this).next_node_id_ = 0;
        (*this).decorators_ = ZoneVector_GraphDecorator_ptr::new(zone);
        (*this).has_simd_ = false;
        (*this).simd_stores_ = internal_ZoneVector_Node_ptr_45226::new(zone);
    }

    pub unsafe fn Decorate(this: *mut Self, node: *mut Node) {
        for decorator in rt::values(
            ZoneVector_GraphDecorator_ptr::begin(&raw mut (*this).decorators_),
            ZoneVector_GraphDecorator_ptr::end(&raw mut (*this).decorators_),
        ) {
            ((**(decorator as *const *const GraphDecorator_vtable)).Decorate)(decorator, node);
        }
    }

    pub unsafe fn AddDecorator(this: *mut Self, decorator: *mut GraphDecorator) {
        ZoneVector_GraphDecorator_ptr::push_back(&raw mut (*this).decorators_, &raw const decorator);
    }

    pub unsafe fn RemoveDecorator(this: *mut Self, decorator: *mut GraphDecorator) {
        let it = find_3557(
            ZoneVector_GraphDecorator_ptr::begin(&raw mut (*this).decorators_),
            ZoneVector_GraphDecorator_ptr::end(&raw mut (*this).decorators_),
            &raw const decorator,
        );
        ZoneVector_GraphDecorator_ptr::erase(&raw mut (*this).decorators_, it);
    }

    pub unsafe fn NewNode_i32(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
        incomplete: bool,
    ) -> *mut Node {
        let node = Self::NewNodeUnchecked(this, op, input_count, inputs, incomplete);
        node
    }

    pub unsafe fn NewNodeUnchecked(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
        incomplete: bool,
    ) -> *mut Node {
        let node = Node::New(Self::zone(this), Self::NextNodeId(this), op, input_count, inputs, incomplete);
        Self::Decorate(this, node);
        node
    }

    pub unsafe fn CloneNode(this: *mut Self, node: *const Node) -> *mut Node {
        let clone = Node::Clone_(Self::zone(this), Self::NextNodeId(this), node);
        Self::Decorate(this, clone);
        clone
    }

    #[inline]
    pub unsafe fn NextNodeId(this: *mut Self) -> u32 {
        let v_1 = (*this).next_node_id_;
        (*this).next_node_id_ = v_1.wrapping_add(1);
        v_1
    }

    pub unsafe fn Print(this: *const Self) {
        {
            rt::large_temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_StdoutStream_AsRPO_0(t_1.live(), &AsRPO::new(this))
        };
    }

    pub unsafe fn RecordSimdStore(this: *mut Self, store: *mut Node) {
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
            &raw mut (*this).simd_stores_,
            &raw const store,
        );
    }

    pub unsafe fn GetSimdStoreNodes(this: *mut Self) -> *const internal_ZoneVector_Node_ptr_45226 {
        &raw const (*this).simd_stores_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFGraph {
    pub zone_: *mut Zone,
    pub start_: *mut Node,
    pub end_: *mut Node,
    pub mark_max_: u32,
    pub next_node_id_: u32,
    pub decorators_: ZoneVector_GraphDecorator_ptr,
    pub has_simd_: bool,
    pub simd_stores_: internal_ZoneVector_Node_ptr_45226,
}

// Scope used when creating a subgraph for inlining. Automatically preserves
// the original start and end nodes of the graph, and resets them when you
// leave the scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFGraph_SubgraphScope {
    pub graph_: *mut TFGraph,
    pub start_: *mut Node,
    pub end_: *mut Node,
}

impl rt::Destroy for TFGraph_SubgraphScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TFGraph_SubgraphScope) { TFGraph_SubgraphScope::dtor(this) }
}

impl TFGraph_SubgraphScope {
    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        Self { graph_: graph, start_: TFGraph::start(graph), end_: TFGraph::end(graph) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TFGraph::SetStart((*this).graph_, (*this).start_);
        TFGraph::SetEnd((*this).graph_, (*this).end_);
    }
}

impl TFGraph {
    // Factory template for nodes with static input counts.
    // Note: Template magic below is used to ensure this method is only considered
    // for argument types convertible to Node* during overload resolution.
    #[inline]
    pub unsafe fn NewNode(this: *mut Self, op: *const Operator) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_0 { __elems_: [__empty { _empty: 0 }; 8] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_0::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_be81(
        this: *mut Self,
        op: *const Operator,
        nodes: SloppyTNode_Int32T,
        nodes_3: SloppyTNode_Int32T,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_0b28(
        this: *mut Self,
        op: *const Operator,
        nodes: SloppyTNode_Uint32T,
        nodes_3: SloppyTNode_Uint32T,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_02aa(
        this: *mut Self,
        op: *const Operator,
        nodes: SloppyTNode_Uint64T,
        nodes_3: SloppyTNode_Uint64T,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_be11(
        this: *mut Self,
        op: *const Operator,
        nodes: SloppyTNode_Word32T,
        nodes_3: SloppyTNode_Word32T,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_BoolT_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_BoolT,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_BoolT(this: *mut Self, op: *const Operator, nodes: TNode_BoolT) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Boolean(this: *mut Self, op: *const Operator, nodes: TNode_Boolean) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Context_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Context,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 {
            __elems_: [nodes.to_Node_ptr(), nodes_3.base.to_Node_ptr(), nodes_4.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Context_Effect(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Context,
        nodes_3: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_False_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_False,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes.to_Node_ptr(), nodes_3, nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_HeapObject_c1d0(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_HeapObject,
        nodes_3: TNode_Context,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.base.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_HeapObject_bdc8(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_HeapObject,
        nodes_3: TNode_Number,
        nodes_4: TNode_Object,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_12d6(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_InstructionStream,
        nodes_3: TNode_Object,
        nodes_4: Effect,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_3 { __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr(), nodes_4.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_JSArray_b88b(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_JSArray,
        nodes_3: TNode_FixedArrayBase,
        nodes_4: TNode_Number,
        nodes_5: TNode_Number,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_JSArray_8cad(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_JSArray,
        nodes_3: TNode_FixedArrayBase,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.base.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_JSArray_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_JSArray,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 {
            __elems_: [nodes.to_Node_ptr(), nodes_3.base.to_Node_ptr(), nodes_4.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_JSFunction_6783(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_JSFunction,
        nodes_3: TNode_Undefined,
        nodes_4: TNode_Object,
        nodes_5: *mut Node,
        nodes_6: TNode_Object,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_8 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5,
                nodes_6.to_Node_ptr(),
                nodes_7.base.base.to_Node_ptr(),
                nodes_8.base.to_Node_ptr(),
                nodes_9.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_8::size(&raw const nodes_arr) as i32,
            array_Node_ptr_8::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_3aa2(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Context,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.base.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_5ec1(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Context,
        nodes_4: *mut Node,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4,
                nodes_5.base.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_8491(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_HeapObject,
        nodes_4: TNode_Object,
        nodes_5: *mut Node,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5,
                nodes_6.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_bfe4(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: TNode_Context,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.base.base.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_36f9(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: TNode_Object,
        nodes_5: TNode_Object,
        nodes_6: TNode_HeapObject,
        nodes_7: TNode_Context,
        nodes_8: FrameState,
        nodes_9: Effect,
        nodes_10: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_9 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6.to_Node_ptr(),
                nodes_7.to_Node_ptr(),
                nodes_8.base.base.to_Node_ptr(),
                nodes_9.base.to_Node_ptr(),
                nodes_10.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_9::size(&raw const nodes_arr) as i32,
            array_Node_ptr_9::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_1318(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: TNode_Object,
        nodes_5: TNode_Object,
        nodes_6: TNode_Object,
        nodes_7: TNode_HeapObject,
        nodes_8: TNode_Context,
        nodes_9: FrameState,
        nodes_10: Effect,
        nodes_11: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_10 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6.to_Node_ptr(),
                nodes_7.to_Node_ptr(),
                nodes_8.to_Node_ptr(),
                nodes_9.base.base.to_Node_ptr(),
                nodes_10.base.to_Node_ptr(),
                nodes_11.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_10::size(&raw const nodes_arr) as i32,
            array_Node_ptr_10::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_669f(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: TNode_Object,
        nodes_5: TNode_Object,
        nodes_6: TNode_Object,
        nodes_7: TNode_Object,
        nodes_8: TNode_HeapObject,
        nodes_9: TNode_Context,
        nodes_10: FrameState,
        nodes_11: Effect,
        nodes_12: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_11 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6.to_Node_ptr(),
                nodes_7.to_Node_ptr(),
                nodes_8.to_Node_ptr(),
                nodes_9.to_Node_ptr(),
                nodes_10.base.base.to_Node_ptr(),
                nodes_11.base.to_Node_ptr(),
                nodes_12.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_11::size(&raw const nodes_arr) as i32,
            array_Node_ptr_11::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_2bb8(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: TNode_Object,
        nodes_5: *mut Node,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5,
                nodes_6.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_17b1(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: TNode_Number,
        nodes_5: TNode_Context,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6.base.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
                nodes_8.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_7a96(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
        nodes_4: FrameState,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr(), nodes_4.base.base.to_Node_ptr(), nodes_5, nodes_6],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_TNode_Object(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Object,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_ef7d(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Undefined,
        nodes_4: TNode_JSFunction,
        nodes_5: TNode_JSFunction,
        nodes_6: *mut Node,
        nodes_7: TNode_Object,
        nodes_8: FrameState,
        nodes_9: Effect,
        nodes_10: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_9 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6,
                nodes_7.to_Node_ptr(),
                nodes_8.base.base.to_Node_ptr(),
                nodes_9.base.to_Node_ptr(),
                nodes_10.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_9::size(&raw const nodes_arr) as i32,
            array_Node_ptr_9::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_087c(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: TNode_Number,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.base.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 {
            __elems_: [nodes.to_Node_ptr(), nodes_3.base.to_Node_ptr(), nodes_4.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_Effect(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_7d7d(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: FrameState,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_4 { __elems_: [nodes.to_Node_ptr(), nodes_3.base.base.to_Node_ptr(), nodes_4, nodes_5] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_e866(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [nodes.to_Node_ptr(), nodes_3, nodes_4, nodes_5.base.to_Node_ptr(), nodes_6.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Object,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes.to_Node_ptr(), nodes_3, nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Object(this: *mut Self, op: *const Operator, nodes: TNode_Object) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Smi(this: *mut Self, op: *const Operator, nodes: TNode_Smi) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_String__1673(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_String_,
        nodes_3: TNode_Number,
        nodes_4: TNode_Number,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_String__e3cf(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_String_,
        nodes_3: TNode_Number,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [
                nodes.to_Node_ptr(),
                nodes_3.to_Node_ptr(),
                nodes_4.base.to_Node_ptr(),
                nodes_5.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_String_(this: *mut Self, op: *const Operator, nodes: TNode_String_) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Uint8T(this: *mut Self, op: *const Operator, nodes: TNode_Uint8T) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_UintPtrT(this: *mut Self, op: *const Operator, nodes: TNode_UintPtrT) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Undefined_4d52(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Undefined,
        nodes_3: TNode_True,
        nodes_4: *mut Node,
        nodes_5: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr(), nodes_4, nodes_5.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Undefined_8c7b(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Undefined,
        nodes_3: TNode_True,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_4 { __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr(), nodes_4, nodes_5] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Undefined_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Undefined,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Undefined(this: *mut Self, op: *const Operator, nodes: TNode_Undefined) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Number_TNode_Number(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Number,
        nodes_3: TNode_Number,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Number_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Number,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes.to_Node_ptr(), nodes_3, nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Number_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Number,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.to_Node_ptr(), nodes_3] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Number(this: *mut Self, op: *const Operator, nodes: TNode_Number) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Word32T_92a2(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Word32T,
        nodes_3: TNode_UintPtrT,
        nodes_4: TNode_UintPtrT,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_3 { __elems_: [nodes.to_Node_ptr(), nodes_3.to_Node_ptr(), nodes_4.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Word32T_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode_Word32T,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 {
            __elems_: [nodes.to_Node_ptr(), nodes_3.base.to_Node_ptr(), nodes_4.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_TNode_Word32T(this: *mut Self, op: *const Operator, nodes: TNode_Word32T) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Control_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: Control,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Control_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: Control,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Control(this: *mut Self, op: *const Operator, nodes: Control) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: Effect,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Effect_Effect_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: Effect,
        nodes_3: Effect,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_3 { __elems_: [nodes.base.to_Node_ptr(), nodes_3.base.to_Node_ptr(), nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Effect_Node_ptr_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: Effect,
        nodes_3: *mut Node,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_3 { __elems_: [nodes.base.to_Node_ptr(), nodes_3, nodes_4.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Effect(this: *mut Self, op: *const Operator, nodes: Effect) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_FrameState_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: FrameState,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 {
            __elems_: [nodes.base.base.to_Node_ptr(), nodes_3.base.to_Node_ptr(), nodes_4.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_FrameState_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: FrameState,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes.base.base.to_Node_ptr(), nodes_3, nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_False_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_False,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_False(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_False,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_FixedArray(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_FixedArray,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_baf7(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Hole,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 {
            __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4.base.to_Node_ptr(), nodes_5.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_Hole(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Hole,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_a757(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_JSArray,
        nodes_4: TNode_Object,
        nodes_5: TNode_HeapObject,
        nodes_6: TNode_Context,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_8 {
            __elems_: [
                nodes,
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6.to_Node_ptr(),
                nodes_7.base.base.to_Node_ptr(),
                nodes_8.base.to_Node_ptr(),
                nodes_9.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_8::size(&raw const nodes_arr) as i32,
            array_Node_ptr_8::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_Map(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Map,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_Null(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Null,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_fbff(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Object,
        nodes_4: TNode_HeapObject,
        nodes_5: TNode_Object,
        nodes_6: *mut Node,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [
                nodes,
                nodes_3.to_Node_ptr(),
                nodes_4.to_Node_ptr(),
                nodes_5.to_Node_ptr(),
                nodes_6,
                nodes_7.base.to_Node_ptr(),
                nodes_8.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_String_(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_String_,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_03ee(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_True,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 { __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4, nodes_5] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_True_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_True,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_99f7(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Undefined,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
        nodes_10: FrameState,
        nodes_11: *mut Node,
        nodes_12: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_11 {
            __elems_: [
                nodes,
                nodes_3.to_Node_ptr(),
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8,
                nodes_9,
                nodes_10.base.base.to_Node_ptr(),
                nodes_11,
                nodes_12,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_11::size(&raw const nodes_arr) as i32,
            array_Node_ptr_11::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_Undefined(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Undefined,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_6fdd(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Number,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 { __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4, nodes_5] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_Number_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Number,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_TNode_Number(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_Number,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_8d9f(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: TNode_UntaggedT,
        nodes_4: TNode_UntaggedT,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [nodes, nodes_3.to_Node_ptr(), nodes_4.to_Node_ptr(), nodes_5, nodes_6, nodes_7],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_3 { __elems_: [nodes, nodes_3.base.to_Node_ptr(), nodes_4.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Effect_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: Effect,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3.base.to_Node_ptr(), nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Effect(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3.base.to_Node_ptr()] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_3ddd(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_HeapObject,
        nodes_5: *mut Node,
        nodes_6: FrameState,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4.to_Node_ptr(),
                nodes_5,
                nodes_6.base.base.to_Node_ptr(),
                nodes_7,
                nodes_8,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_670f(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_Hole,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 { __elems_: [nodes, nodes_3, nodes_4.to_Node_ptr(), nodes_5, nodes_6] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr_TNode_Hole(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_Hole,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3, nodes_4.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_8c05(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_Object,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4.to_Node_ptr(),
                nodes_5.base.base.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
                nodes_7,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_7bae(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_Object,
        nodes_5: FrameState,
        nodes_6: *mut Node,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4.to_Node_ptr(),
                nodes_5.base.base.to_Node_ptr(),
                nodes_6,
                nodes_7.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_9793(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_Undefined,
        nodes_5: *mut Node,
        nodes_6: FrameState,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4.to_Node_ptr(),
                nodes_5,
                nodes_6.base.base.to_Node_ptr(),
                nodes_7,
                nodes_8,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_a31e(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode_Undefined,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3, nodes_4.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3, nodes_4.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr_Effect_Control(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_4 { __elems_: [nodes, nodes_3, nodes_4.base.to_Node_ptr(), nodes_5.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_9eff(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: FrameState,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_5 { __elems_: [nodes, nodes_3, nodes_4.base.base.to_Node_ptr(), nodes_5, nodes_6] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_d1f8(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: TNode_HeapObject,
        nodes_6: *mut Node,
        nodes_7: FrameState,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_8 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5.to_Node_ptr(),
                nodes_6,
                nodes_7.base.base.to_Node_ptr(),
                nodes_8,
                nodes_9,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_8::size(&raw const nodes_arr) as i32,
            array_Node_ptr_8::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_a9da(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: TNode_Number,
        nodes_6: Effect,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_5 { __elems_: [nodes, nodes_3, nodes_4, nodes_5.to_Node_ptr(), nodes_6.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_5eb4(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 { __elems_: [nodes, nodes_3, nodes_4, nodes_5.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_8bc6(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [nodes, nodes_3, nodes_4, nodes_5.base.to_Node_ptr(), nodes_6.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_435b(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: Effect,
        nodes_6: StartNode,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 {
            __elems_: [nodes, nodes_3, nodes_4, nodes_5.base.to_Node_ptr(), nodes_6.base.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_c514(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 { __elems_: [nodes, nodes_3, nodes_4, nodes_5.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_f68d(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5.base.base.to_Node_ptr(),
                nodes_6.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_c7fb(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: FrameState,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_6 { __elems_: [nodes, nodes_3, nodes_4, nodes_5.base.base.to_Node_ptr(), nodes_6, nodes_7] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_0334(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 {
            __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6.base.to_Node_ptr(), nodes_7.base.to_Node_ptr()],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_ca20(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6.base.base.to_Node_ptr(),
                nodes_7.base.to_Node_ptr(),
                nodes_8,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_866d(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: FrameState,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6.base.base.to_Node_ptr(), nodes_7, nodes_8],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_4616(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_7 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7.base.to_Node_ptr(),
                nodes_8.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_47ac(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_8 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7.base.base.to_Node_ptr(),
                nodes_8.base.to_Node_ptr(),
                nodes_9.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_8::size(&raw const nodes_arr) as i32,
            array_Node_ptr_8::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_1e7f(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: FrameState,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_6 { __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7.base.base.to_Node_ptr()] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_37f9(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: FrameState,
        nodes_9: *mut Node,
        nodes_10: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_9 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8.base.base.to_Node_ptr(),
                nodes_9,
                nodes_10,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_9::size(&raw const nodes_arr) as i32,
            array_Node_ptr_9::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_05c1(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: Effect,
        nodes_10: Control,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_9 {
            __elems_: [
                nodes,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8,
                nodes_9.base.to_Node_ptr(),
                nodes_10.base.to_Node_ptr(),
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_9::size(&raw const nodes_arr) as i32,
            array_Node_ptr_9::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_b0f1(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
        nodes_10: *mut Node,
        nodes_11: *mut Node,
        nodes_12: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_11 {
            __elems_: [
                nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10, nodes_11, nodes_12,
            ],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_11::size(&raw const nodes_arr) as i32,
            array_Node_ptr_11::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_0ee0(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
        nodes_10: *mut Node,
        nodes_11: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_10 {
            __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10, nodes_11],
        };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_10::size(&raw const nodes_arr) as i32,
            array_Node_ptr_10::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_25e6(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_8 { __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_8::size(&raw const nodes_arr) as i32,
            array_Node_ptr_8::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_c434(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array_Node_ptr_7 { __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_7::size(&raw const nodes_arr) as i32,
            array_Node_ptr_7::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_8d33(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_6 { __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_6::size(&raw const nodes_arr) as i32,
            array_Node_ptr_6::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_6ece(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_5 { __elems_: [nodes, nodes_3, nodes_4, nodes_5, nodes_6] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_5::size(&raw const nodes_arr) as i32,
            array_Node_ptr_5::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_7d0a(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_4 { __elems_: [nodes, nodes_3, nodes_4, nodes_5] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_4::size(&raw const nodes_arr) as i32,
            array_Node_ptr_4::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_3 { __elems_: [nodes, nodes_3, nodes_4] };
        Self::NewNode_i32(
            this,
            op,
            array_Node_ptr_3::size(&raw const nodes_arr) as i32,
            array_Node_ptr_3::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_2 { __elems_: [nodes, nodes_3] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_2::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr(this: *mut Self, op: *const Operator, nodes: *mut Node) -> *mut Node {
        let mut nodes_arr = array_Node_ptr_1 { __elems_: [nodes] };
        Self::NewNode_i32(this, op, nodes_arr.size() as i32, array_Node_ptr_1::data(&raw mut nodes_arr), false)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Node { (*this).start_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut Node { (*this).end_ }

    #[inline]
    pub unsafe fn SetStart(this: *mut Self, start: *mut Node) { (*this).start_ = start; }

    #[inline]
    pub unsafe fn SetEnd(this: *mut Self, end: *mut Node) { (*this).end_ = end; }

    #[inline]
    pub unsafe fn NodeCount(this: *const Self) -> usize { (*this).next_node_id_ as usize }
}

// A graph decorator can be used to add behavior to the creation of nodes
// in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphDecorator_vtable {
    pub destroy: unsafe fn(*mut GraphDecorator),
    pub delete: unsafe fn(*mut GraphDecorator),
    pub Decorate: unsafe fn(*mut GraphDecorator, *mut Node),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphDecorator {
    pub vptr: *const rt::Table,
}

pub static GraphDecorator_VTABLE: rt::Const<(rt::VTable<GraphDecorator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphDecorator_vtable {
        destroy: GraphDecorator::dtor,
        delete: |p0| unsafe {
            GraphDecorator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<GraphDecorator>());
        },
        Decorate: |p0, p1| rt::pure_virtual(),
    },
},));

impl GraphDecorator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GraphDecorator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
