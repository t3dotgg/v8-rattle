// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph.cc, src/compiler/turbofan-graph.h

use crate::lib::algorithm::find_ptr;
use crate::lib::array::{array, array_0_2};
use crate::lib::ostream::shl_3;
use crate::lib::utility::__empty;
use crate::src::codegen::tnode::{SloppyTNode, TNode, UintPtrT, UntaggedT, Word32T};
use crate::src::compiler::common_operator::{FrameState, StartNode};
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::union::Number;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::{ConstructWithZone, Zone, ZoneObject};
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFGraph {
    pub zone: *mut Zone,
    pub start: *mut Node,
    pub end: *mut Node,
    pub mark_max: u32,
    pub next_node_id: u32,
    pub decorators: ZoneVector<*mut GraphDecorator>,
    pub has_simd: bool,
    pub simd_stores: NodeVector,
}

/// Scope used when creating a subgraph for inlining. Automatically preserves
/// the original start and end nodes of the graph, and resets them when you
/// leave the scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubgraphScope {
    pub graph: *mut TFGraph,
    pub start: *mut Node,
    pub end: *mut Node,
}

impl SubgraphScope {
    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        Self { graph, start: TFGraph::start(graph), end: TFGraph::end(graph) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TFGraph::set_start((*this).graph, (*this).start);
        TFGraph::set_end((*this).graph, (*this).end);
    }
}

impl rt::Destroy for SubgraphScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubgraphScope) { SubgraphScope::destroy(this) }
}

impl TFGraph {
    /// Factory template for nodes with static input counts.
    /// Note: Template magic below is used to ensure this method is only considered
    /// for argument types convertible to Node* during overload resolution.
    #[inline]
    pub unsafe fn new_node_2(this: *mut Self, op: *const Operator) -> *mut Node {
        let mut nodes_arr =
            array_0_2::<*mut Node> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array_0_2::<*mut Node>::data(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_sloppy_t_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: SloppyTNode<T>,
        nodes_2: SloppyTNode<T>,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.base.to_node_ptr(), nodes_2.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_operator_t_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.to_node_ptr(), nodes_2] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_operator_t_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 1> { __elems: [nodes.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 1>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_t_node_control<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: Effect,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> {
            __elems: [nodes.to_node_ptr(), nodes_2.base.to_node_ptr(), nodes_3.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_t_node_operator<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.to_node_ptr(), nodes_2.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_operator<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes.to_node_ptr(), nodes_2, nodes_3] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_t_node_effect<T: Copy, U: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: TNode<U>,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.base.to_node_ptr(),
                nodes_4.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_number<T: Copy, U: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: TNode<Number>,
        nodes_3: TNode<U>,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.base.to_node_ptr(),
                nodes_5.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_t_node_object<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<T>,
        nodes_3: TNode<Object>,
        nodes_4: *mut Node,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4,
                nodes_5.base.to_node_ptr(),
                nodes_6.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_t_node_operator<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<T>,
        nodes_2: TNode<T>,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_t_node_node_operator<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<T>,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes, nodes_2.to_node_ptr(), nodes_3] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<T>,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes, nodes_2.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_t_node_node_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<T>,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> { __elems: [nodes, nodes_2.to_node_ptr(), nodes_3, nodes_4] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_t_node_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: TNode<T>,
        nodes_4: *mut Node,
        nodes_5: FrameState,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 7> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3.to_node_ptr(),
                nodes_4,
                nodes_5.base.base.to_node_ptr(),
                nodes_6,
                nodes_7,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_t_node_operator<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: TNode<T>,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<InstructionStream>,
        nodes_2: TNode<Object>,
        nodes_3: Effect,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_fixed_array_base(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<JSArray>,
        nodes_2: TNode<FixedArrayBase>,
        nodes_3: TNode<Number>,
        nodes_4: TNode<Number>,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.base.to_node_ptr(),
                nodes_6.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_undefined_js_function(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<JSFunction>,
        nodes_2: TNode<Undefined>,
        nodes_3: TNode<Object>,
        nodes_4: *mut Node,
        nodes_5: TNode<Object>,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 8> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4,
                nodes_5.to_node_ptr(),
                nodes_6.base.base.to_node_ptr(),
                nodes_7.base.to_node_ptr(),
                nodes_8.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 8>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 8>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_context(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Context>,
        nodes_3: *mut Node,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3,
                nodes_4.base.to_node_ptr(),
                nodes_5.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_frame_state(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Context>,
        nodes_4: FrameState,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.base.base.to_node_ptr(),
                nodes_5.base.to_node_ptr(),
                nodes_6.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_object(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Object>,
        nodes_4: TNode<Object>,
        nodes_5: TNode<HeapObject>,
        nodes_6: TNode<Context>,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 9> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.base.base.to_node_ptr(),
                nodes_8.base.to_node_ptr(),
                nodes_9.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 9>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 9>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_operator(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Object>,
        nodes_4: TNode<Object>,
        nodes_5: TNode<Object>,
        nodes_6: TNode<HeapObject>,
        nodes_7: TNode<Context>,
        nodes_8: FrameState,
        nodes_9: Effect,
        nodes_10: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 10> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.base.base.to_node_ptr(),
                nodes_9.base.to_node_ptr(),
                nodes_10.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 10>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 10>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_control(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Object>,
        nodes_4: TNode<Object>,
        nodes_5: TNode<Object>,
        nodes_6: TNode<Object>,
        nodes_7: TNode<HeapObject>,
        nodes_8: TNode<Context>,
        nodes_9: FrameState,
        nodes_10: Effect,
        nodes_11: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 11> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
                nodes_9.base.base.to_node_ptr(),
                nodes_10.base.to_node_ptr(),
                nodes_11.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 11>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 11>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_number(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Number>,
        nodes_4: TNode<Context>,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 7> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.base.base.to_node_ptr(),
                nodes_6.base.to_node_ptr(),
                nodes_7.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_node(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: FrameState,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.base.base.to_node_ptr(), nodes_4, nodes_5],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_undefined_object(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: TNode<Undefined>,
        nodes_3: TNode<JSFunction>,
        nodes_4: TNode<JSFunction>,
        nodes_5: *mut Node,
        nodes_6: TNode<Object>,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 9> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5,
                nodes_6.to_node_ptr(),
                nodes_7.base.base.to_node_ptr(),
                nodes_8.base.to_node_ptr(),
                nodes_9.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 9>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 9>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_frame_state(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: FrameState,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 4> { __elems: [nodes.to_node_ptr(), nodes_2.base.base.to_node_ptr(), nodes_3, nodes_4] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Object>,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [nodes.to_node_ptr(), nodes_2, nodes_3, nodes_4.base.to_node_ptr(), nodes_5.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_true_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Undefined>,
        nodes_2: TNode<True>,
        nodes_3: *mut Node,
        nodes_4: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> {
            __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3, nodes_4.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_true_node(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Undefined>,
        nodes_2: TNode<True>,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 4> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3, nodes_4] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_uint_ptr_t(
        this: *mut Self,
        op: *const Operator,
        nodes: TNode<Word32T>,
        nodes_2: TNode<UintPtrT>,
        nodes_3: TNode<UintPtrT>,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_control_control(
        this: *mut Self,
        op: *const Operator,
        nodes: Control,
        nodes_2: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.base.to_node_ptr(), nodes_2.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_operator_control(
        this: *mut Self,
        op: *const Operator,
        nodes: Control,
        nodes_2: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.base.to_node_ptr(), nodes_2] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_operator_control(this: *mut Self, op: *const Operator, nodes: Control) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 1> { __elems: [nodes.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 1>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_control_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: Effect,
        nodes_2: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes.base.to_node_ptr(), nodes_2.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: Effect,
        nodes_2: Effect,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 3> { __elems: [nodes.base.to_node_ptr(), nodes_2.base.to_node_ptr(), nodes_3] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_control_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: Effect,
        nodes_2: *mut Node,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 3> { __elems: [nodes.base.to_node_ptr(), nodes_2, nodes_3.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_operator_effect(this: *mut Self, op: *const Operator, nodes: Effect) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 1> { __elems: [nodes.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 1>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_frame_state(
        this: *mut Self,
        op: *const Operator,
        nodes: FrameState,
        nodes_2: Effect,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> {
            __elems: [nodes.base.base.to_node_ptr(), nodes_2.base.to_node_ptr(), nodes_3.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_operator_2(
        this: *mut Self,
        op: *const Operator,
        nodes: FrameState,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes.base.base.to_node_ptr(), nodes_2, nodes_3] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_hole(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<Hole>,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> {
            __elems: [nodes, nodes_2.to_node_ptr(), nodes_3.base.to_node_ptr(), nodes_4.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_js_array(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<JSArray>,
        nodes_3: TNode<Object>,
        nodes_4: TNode<HeapObject>,
        nodes_5: TNode<Context>,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 8> {
            __elems: [
                nodes,
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.base.base.to_node_ptr(),
                nodes_7.base.to_node_ptr(),
                nodes_8.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 8>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 8>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_object_heap_object(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<Object>,
        nodes_3: TNode<HeapObject>,
        nodes_4: TNode<Object>,
        nodes_5: *mut Node,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 7> {
            __elems: [
                nodes,
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5,
                nodes_6.base.to_node_ptr(),
                nodes_7.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_undefined_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<Undefined>,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: FrameState,
        nodes_10: *mut Node,
        nodes_11: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 11> {
            __elems: [
                nodes,
                nodes_2.to_node_ptr(),
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8,
                nodes_9.base.base.to_node_ptr(),
                nodes_10,
                nodes_11,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 11>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 11>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_untagged_t(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: TNode<UntaggedT>,
        nodes_3: TNode<UntaggedT>,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [nodes, nodes_2.to_node_ptr(), nodes_3.to_node_ptr(), nodes_4, nodes_5, nodes_6],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_control_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes, nodes_2.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_node_control(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: Effect,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 3> { __elems: [nodes, nodes_2.base.to_node_ptr(), nodes_3.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_node_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: Effect,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes, nodes_2.base.to_node_ptr(), nodes_3] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_effect_node_operator(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes, nodes_2.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_hole(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: TNode<Hole>,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 5> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4, nodes_5] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_object_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: TNode<Object>,
        nodes_4: FrameState,
        nodes_5: Effect,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3.to_node_ptr(),
                nodes_4.base.base.to_node_ptr(),
                nodes_5.base.to_node_ptr(),
                nodes_6,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_object_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: TNode<Object>,
        nodes_4: FrameState,
        nodes_5: *mut Node,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3.to_node_ptr(),
                nodes_4.base.base.to_node_ptr(),
                nodes_5,
                nodes_6.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_control_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes, nodes_2, nodes_3.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_effect(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 4> { __elems: [nodes, nodes_2, nodes_3.base.to_node_ptr(), nodes_4.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_frame_state(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: FrameState,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 5> { __elems: [nodes, nodes_2, nodes_3.base.base.to_node_ptr(), nodes_4, nodes_5] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_heap_object(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode<HeapObject>,
        nodes_5: *mut Node,
        nodes_6: FrameState,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 8> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4.to_node_ptr(),
                nodes_5,
                nodes_6.base.base.to_node_ptr(),
                nodes_7,
                nodes_8,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 8>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 8>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_number(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: TNode<Number>,
        nodes_5: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_control(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> { __elems: [nodes, nodes_2, nodes_3, nodes_4.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect_2(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4.base.to_node_ptr(), nodes_5.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect_3(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Effect,
        nodes_5: StartNode,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4.base.to_node_ptr(), nodes_5.base.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect_4(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: Effect,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> { __elems: [nodes, nodes_2, nodes_3, nodes_4.base.to_node_ptr()] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_frame_state(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: FrameState,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4.base.base.to_node_ptr(),
                nodes_5.base.to_node_ptr(),
                nodes_6.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_frame_state_2(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: FrameState,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4.base.base.to_node_ptr(), nodes_5, nodes_6],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5.base.to_node_ptr(), nodes_6.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_2(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 7> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5.base.base.to_node_ptr(),
                nodes_6.base.to_node_ptr(),
                nodes_7,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_3(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: FrameState,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 7> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5.base.base.to_node_ptr(), nodes_6, nodes_7],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_4(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 7> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6.base.to_node_ptr(),
                nodes_7.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_5(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 8> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6.base.base.to_node_ptr(),
                nodes_7.base.to_node_ptr(),
                nodes_8.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 8>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 8>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_6(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: FrameState,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6.base.base.to_node_ptr()],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_7(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: FrameState,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 9> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7.base.base.to_node_ptr(),
                nodes_8,
                nodes_9,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 9>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 9>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_8(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 9> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8.base.to_node_ptr(),
                nodes_9.base.to_node_ptr(),
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 9>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 9>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_9(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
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
        let mut nodes_arr = array::<*mut Node, 11> {
            __elems: [
                nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10, nodes_11,
            ],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 11>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 11>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_10(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
        nodes_9: *mut Node,
        nodes_10: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 10> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10],
        };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 10>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 10>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_12(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
        nodes_8: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 8> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 8>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 8>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_13(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
        nodes_7: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr =
            array::<*mut Node, 7> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 7>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 7>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_14(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 6> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 6>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 6>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_15(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 5> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 5>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 5>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_16(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 4> { __elems: [nodes, nodes_2, nodes_3, nodes_4] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 4>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 4>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_node_operator_3(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 3> { __elems: [nodes, nodes_2, nodes_3] };
        Self::new_node_with_input_count(
            this,
            op,
            array::<*mut Node, 3>::size_2(&raw const nodes_arr) as i32,
            array::<*mut Node, 3>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_node_operator_node(
        this: *mut Self,
        op: *const Operator,
        nodes: *mut Node,
        nodes_2: *mut Node,
    ) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 2> { __elems: [nodes, nodes_2] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 2>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_node_operator_node(this: *mut Self, op: *const Operator, nodes: *mut Node) -> *mut Node {
        let mut nodes_arr = array::<*mut Node, 1> { __elems: [nodes] };
        Self::new_node_with_input_count(
            this,
            op,
            nodes_arr.size() as i32,
            array::<*mut Node, 1>::data_mut(&raw mut nodes_arr),
            false,
        )
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut Node { (*this).start }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut Node { (*this).end }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, start: *mut Node) { (*this).start = start; }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: *mut Node) { (*this).end = end; }

    #[inline]
    pub unsafe fn node_count(this: *const Self) -> usize { (*this).next_node_id as usize }
}

/// A graph decorator can be used to add behavior to the creation of nodes
/// in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphDecorator {
    pub vptr: *const rt::Table,
}

impl GraphDecorator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(GRAPH_DECORATOR_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        ((**(this as *const *const GraphDecoratorVtable)).decorate)(this, node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphDecoratorVtable {
    pub destroy: unsafe fn(*mut GraphDecorator),
    pub delete: unsafe fn(*mut GraphDecorator),
    pub decorate: unsafe fn(*mut GraphDecorator, *mut Node),
}

pub static GRAPH_DECORATOR_VTABLE: rt::Const<(rt::VTable<GraphDecoratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphDecoratorVtable {
        destroy: GraphDecorator::destroy,
        delete: |p0| unsafe {
            GraphDecorator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<GraphDecorator>());
        },
        decorate: |p0, p1| rt::pure_virtual(),
    },
},));

impl TFGraph {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).start = std::ptr::null_mut::<Node>();
        (*this).end = std::ptr::null_mut::<Node>();
        (*this).mark_max = 0;
        (*this).next_node_id = 0;
        (*this).decorators = ZoneVector::<*mut GraphDecorator>::new(zone);
        (*this).has_simd = false;
        (*this).simd_stores = NodeVector::new(zone);
    }
}

rt::forward!(TFGraph as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

impl TFGraph {
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        for decorator in rt::values(
            ZoneVector::<*mut GraphDecorator>::begin_mut(&raw mut (*this).decorators),
            ZoneVector::<*mut GraphDecorator>::end_mut(&raw mut (*this).decorators),
        ) {
            GraphDecorator::decorate(decorator, node);
        }
    }

    pub unsafe fn add_decorator(this: *mut Self, decorator: *mut GraphDecorator) {
        ZoneVector::<*mut GraphDecorator>::push_back_copy(&raw mut (*this).decorators, &raw const decorator);
    }

    pub unsafe fn remove_decorator(this: *mut Self, decorator: *mut GraphDecorator) {
        let it = find_ptr::<*mut *mut GraphDecorator, *const *mut GraphDecorator, *mut GraphDecorator>(
            ZoneVector::<*mut GraphDecorator>::begin_mut(&raw mut (*this).decorators),
            ZoneVector::<*mut GraphDecorator>::end_mut(&raw mut (*this).decorators),
            &raw const decorator,
        );
        ZoneVector::<*mut GraphDecorator>::erase(&raw mut (*this).decorators, it);
    }

    /// Factory that checks the input count.
    pub unsafe fn new_node_with_input_count(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
        incomplete: bool,
    ) -> *mut Node {
        let node = Self::new_node_unchecked(this, op, input_count, inputs, incomplete);
        node
    }

    /// Base implementation used by all factory methods.
    pub unsafe fn new_node_unchecked(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
        incomplete: bool,
    ) -> *mut Node {
        let node = Node::make(Self::zone(this), Self::next_node_id(this), op, input_count, inputs, incomplete);
        Self::decorate(this, node);
        node
    }

    /// Clone the {node}, and assign a new node id to the copy.
    pub unsafe fn clone_node(this: *mut Self, node: *const Node) -> *mut Node {
        let clone = Node::clone(Self::zone(this), Self::next_node_id(this), node);
        Self::decorate(this, clone);
        clone
    }

    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        // A node's id is internally stored in a bit field using fewer bits than
        // node_id (see Node::IdField). Hence the addition below won't ever overflow.
        let v = (*this).next_node_id;
        (*this).next_node_id = v.wrapping_add(1);
        v
    }

    /// Very simple print API usable in a debugger.
    pub unsafe fn print(this: *const Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_3::<StdoutStream, *const AsRPO>(t.live(), &AsRPO::new(this));
        }
    }

    pub unsafe fn record_simd_store(this: *mut Self, store: *mut Node) {
        NodeVector::push_back_copy(&raw mut (*this).simd_stores, &raw const store);
    }

    pub unsafe fn get_simd_store_nodes(this: *mut Self) -> *const NodeVector { &raw const (*this).simd_stores }
}
