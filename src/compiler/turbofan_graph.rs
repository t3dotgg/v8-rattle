// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph.cc, src/compiler/turbofan-graph.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::algorithm::find;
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
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TFGraph {
    pub zone: Ptr<Zone>,
    pub start: Ptr<Node>,
    pub end: Ptr<Node>,
    pub mark_max: u32,
    pub next_node_id: u32,
    pub decorators: ZoneVector<Ptr<GraphDecorator>>,
    pub has_simd: bool,
    pub simd_stores: NodeVector,
}

/// Scope used when creating a subgraph for inlining. Automatically preserves
/// the original start and end nodes of the graph, and resets them when you
/// leave the scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubgraphScope {
    pub graph: Ptr<TFGraph>,
    pub start: Ptr<Node>,
    pub end: Ptr<Node>,
}

impl SubgraphScope {
    #[inline]
    pub unsafe fn new(graph: Ptr<TFGraph>) -> Self { Self { graph, start: graph.start(), end: graph.end() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.graph.set_start(self.start);
        self.graph.set_end(self.end);
    }
}

impl rt::Destroy for SubgraphScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubgraphScope) { SubgraphScope::destroy(&*this) }
}

impl TFGraph {
    /// Factory template for nodes with static input counts.
    /// Note: Template magic below is used to ensure this method is only considered
    /// for argument types convertible to Node* during overload resolution.
    #[inline]
    pub unsafe fn new_node_2(&self, op: Ptr<Operator>) -> Ptr<Node> {
        let nodes_arr = array_0_2::<Ptr<Node>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data(), false)
    }

    #[inline]
    pub unsafe fn new_node_sloppy_t_node<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: SloppyTNode<T>,
        nodes_2: SloppyTNode<T>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_operator_t_node<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_operator_t_node<T: Copy>(&self, op: Ptr<Operator>, nodes: TNode<T>) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 1> { __elems: [nodes.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_t_node_control<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: Effect,
        nodes_3: Control,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_t_node_operator<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: Effect,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_operator<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2, nodes_3] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_t_node_effect<T: Copy, U: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: TNode<U>,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> {
            __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr(), nodes_4.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_number<T: Copy, U: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: TNode<Number>,
        nodes_3: TNode<U>,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_t_node_object<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<T>,
        nodes_3: TNode<Object>,
        nodes_4: Ptr<Node>,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4,
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_t_node<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Context>,
        nodes_4: Effect,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> {
            __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr(), nodes_4.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_t_node_operator<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<T>,
        nodes_2: TNode<T>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_t_node_node_operator<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<T>,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes, nodes_2.to_node_ptr(), nodes_3] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node<T: Copy>(&self, op: Ptr<Operator>, nodes: Ptr<Node>, nodes_2: TNode<T>) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes, nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_t_node_node_node<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<T>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> { __elems: [nodes, nodes_2.to_node_ptr(), nodes_3, nodes_4] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_t_node_node<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: TNode<T>,
        nodes_4: Ptr<Node>,
        nodes_5: FrameState,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 7> {
            __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4, nodes_5.to_node_ptr(), nodes_6, nodes_7],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_t_node_operator<T: Copy>(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: TNode<T>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_instruction_stream(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<InstructionStream>,
        nodes_2: TNode<Object>,
        nodes_3: Effect,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_fixed_array_base(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<JSArray>,
        nodes_2: TNode<FixedArrayBase>,
        nodes_3: TNode<Number>,
        nodes_4: TNode<Number>,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_undefined_js_function(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<JSFunction>,
        nodes_2: TNode<Undefined>,
        nodes_3: TNode<Object>,
        nodes_4: Ptr<Node>,
        nodes_5: TNode<Object>,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 8> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4,
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_context(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<Context>,
        nodes_3: Ptr<Node>,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3,
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_frame_state(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Context>,
        nodes_4: FrameState,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_object(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Object>,
        nodes_4: TNode<Object>,
        nodes_5: TNode<HeapObject>,
        nodes_6: TNode<Context>,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 9> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
                nodes_9.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_operator(
        &self,
        op: Ptr<Operator>,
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
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 10> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
                nodes_9.to_node_ptr(),
                nodes_10.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_control(
        &self,
        op: Ptr<Operator>,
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
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 11> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
                nodes_9.to_node_ptr(),
                nodes_10.to_node_ptr(),
                nodes_11.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_number(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<Number>,
        nodes_4: TNode<Context>,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 7> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_node(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<Object>,
        nodes_3: FrameState,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> {
            __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr(), nodes_4, nodes_5],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_undefined_object(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: TNode<Undefined>,
        nodes_3: TNode<JSFunction>,
        nodes_4: TNode<JSFunction>,
        nodes_5: Ptr<Node>,
        nodes_6: TNode<Object>,
        nodes_7: FrameState,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 9> {
            __elems: [
                nodes.to_node_ptr(),
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5,
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
                nodes_9.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_frame_state(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: FrameState,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 4> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3, nodes_4] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Object>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> {
            __elems: [nodes.to_node_ptr(), nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_true_effect(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Undefined>,
        nodes_2: TNode<True>,
        nodes_3: Ptr<Node>,
        nodes_4: Effect,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> {
            __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3, nodes_4.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_true_node(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Undefined>,
        nodes_2: TNode<True>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 4> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3, nodes_4] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_uint_ptr_t(
        &self,
        op: Ptr<Operator>,
        nodes: TNode<Word32T>,
        nodes_2: TNode<UintPtrT>,
        nodes_3: TNode<UintPtrT>,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_control_control(&self, op: Ptr<Operator>, nodes: Control, nodes_2: Control) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_operator_control(
        &self,
        op: Ptr<Operator>,
        nodes: Control,
        nodes_2: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_operator_control(&self, op: Ptr<Operator>, nodes: Control) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 1> { __elems: [nodes.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_control_effect(&self, op: Ptr<Operator>, nodes: Effect, nodes_2: Control) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_effect(
        &self,
        op: Ptr<Operator>,
        nodes: Effect,
        nodes_2: Effect,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_control_effect(
        &self,
        op: Ptr<Operator>,
        nodes: Effect,
        nodes_2: Ptr<Node>,
        nodes_3: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2, nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_operator_effect(&self, op: Ptr<Operator>, nodes: Effect) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 1> { __elems: [nodes.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_frame_state(
        &self,
        op: Ptr<Operator>,
        nodes: FrameState,
        nodes_2: Effect,
        nodes_3: Control,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2.to_node_ptr(), nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_operator_2(
        &self,
        op: Ptr<Operator>,
        nodes: FrameState,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes.to_node_ptr(), nodes_2, nodes_3] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_hole(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<Hole>,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> {
            __elems: [nodes, nodes_2.to_node_ptr(), nodes_3.to_node_ptr(), nodes_4.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_js_array(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<JSArray>,
        nodes_3: TNode<Object>,
        nodes_4: TNode<HeapObject>,
        nodes_5: TNode<Context>,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 8> {
            __elems: [
                nodes,
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5.to_node_ptr(),
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_object_heap_object(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<Object>,
        nodes_3: TNode<HeapObject>,
        nodes_4: TNode<Object>,
        nodes_5: Ptr<Node>,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 7> {
            __elems: [
                nodes,
                nodes_2.to_node_ptr(),
                nodes_3.to_node_ptr(),
                nodes_4.to_node_ptr(),
                nodes_5,
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_undefined_node(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<Undefined>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
        nodes_8: Ptr<Node>,
        nodes_9: FrameState,
        nodes_10: Ptr<Node>,
        nodes_11: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 11> {
            __elems: [
                nodes,
                nodes_2.to_node_ptr(),
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8,
                nodes_9.to_node_ptr(),
                nodes_10,
                nodes_11,
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_untagged_t(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: TNode<UntaggedT>,
        nodes_3: TNode<UntaggedT>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [nodes, nodes_2.to_node_ptr(), nodes_3.to_node_ptr(), nodes_4, nodes_5, nodes_6],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_control_node(&self, op: Ptr<Operator>, nodes: Ptr<Node>, nodes_2: Control) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes, nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_node_control(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Effect,
        nodes_3: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes, nodes_2.to_node_ptr(), nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_node_node(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Effect,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes, nodes_2.to_node_ptr(), nodes_3] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_effect_node_operator(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Effect,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes, nodes_2.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_hole(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: TNode<Hole>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4, nodes_5] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_object_effect(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: TNode<Object>,
        nodes_4: FrameState,
        nodes_5: Effect,
        nodes_6: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4.to_node_ptr(), nodes_5.to_node_ptr(), nodes_6],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_object_node(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: TNode<Object>,
        nodes_4: FrameState,
        nodes_5: Ptr<Node>,
        nodes_6: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4.to_node_ptr(), nodes_5, nodes_6.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_control_node(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_effect(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Effect,
        nodes_4: Control,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 4> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_frame_state(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: FrameState,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> { __elems: [nodes, nodes_2, nodes_3.to_node_ptr(), nodes_4, nodes_5] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_heap_object(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: TNode<HeapObject>,
        nodes_5: Ptr<Node>,
        nodes_6: FrameState,
        nodes_7: Ptr<Node>,
        nodes_8: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 8> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5, nodes_6.to_node_ptr(), nodes_7, nodes_8],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_number(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: TNode<Number>,
        nodes_5: Effect,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 5> { __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_control(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> { __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect_2(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Effect,
        nodes_5: Control,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 5> { __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect_3(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Effect,
        nodes_5: StartNode,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 5> { __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_effect_4(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Effect,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> { __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_frame_state(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: FrameState,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5.to_node_ptr(), nodes_6.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_frame_state_2(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: FrameState,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 6> { __elems: [nodes, nodes_2, nodes_3, nodes_4.to_node_ptr(), nodes_5, nodes_6] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Effect,
        nodes_6: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5.to_node_ptr(), nodes_6.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_2(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: FrameState,
        nodes_6: Effect,
        nodes_7: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 7> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5.to_node_ptr(), nodes_6.to_node_ptr(), nodes_7],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_3(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: FrameState,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 7> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5.to_node_ptr(), nodes_6, nodes_7],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_4(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Effect,
        nodes_7: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 7> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6.to_node_ptr(), nodes_7.to_node_ptr()],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_5(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: FrameState,
        nodes_7: Effect,
        nodes_8: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 8> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6.to_node_ptr(),
                nodes_7.to_node_ptr(),
                nodes_8.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_6(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: FrameState,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 6> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6.to_node_ptr()] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_7(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: FrameState,
        nodes_8: Ptr<Node>,
        nodes_9: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 9> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7.to_node_ptr(), nodes_8, nodes_9],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_node_node_8(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
        nodes_8: Effect,
        nodes_9: Control,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 9> {
            __elems: [
                nodes,
                nodes_2,
                nodes_3,
                nodes_4,
                nodes_5,
                nodes_6,
                nodes_7,
                nodes_8.to_node_ptr(),
                nodes_9.to_node_ptr(),
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_11_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
        nodes_8: Ptr<Node>,
        nodes_9: Ptr<Node>,
        nodes_10: Ptr<Node>,
        nodes_11: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 11> {
            __elems: [
                nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10, nodes_11,
            ],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_10_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
        nodes_8: Ptr<Node>,
        nodes_9: Ptr<Node>,
        nodes_10: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 10> {
            __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8, nodes_9, nodes_10],
        };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_8_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
        nodes_8: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 8> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7, nodes_8] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_7_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
        nodes_7: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr =
            array::<Ptr<Node>, 7> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6, nodes_7] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_6_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
        nodes_6: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 6> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5, nodes_6] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_5_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
        nodes_5: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 5> { __elems: [nodes, nodes_2, nodes_3, nodes_4, nodes_5] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_4_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 4> { __elems: [nodes, nodes_2, nodes_3, nodes_4] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_3_nodes(
        &self,
        op: Ptr<Operator>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 3> { __elems: [nodes, nodes_2, nodes_3] };
        self.new_node_with_input_count(op, nodes_arr.size_2() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_2_nodes(&self, op: Ptr<Operator>, nodes: Ptr<Node>, nodes_2: Ptr<Node>) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 2> { __elems: [nodes, nodes_2] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn new_node_with_node(&self, op: Ptr<Operator>, nodes: Ptr<Node>) -> Ptr<Node> {
        let nodes_arr = array::<Ptr<Node>, 1> { __elems: [nodes] };
        self.new_node_with_input_count(op, nodes_arr.size() as i32, nodes_arr.data_mut(), false)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<Node> { self.start }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<Node> { self.end }

    #[inline]
    pub unsafe fn set_start(&self, start: Ptr<Node>) { self.m().start = start; }

    #[inline]
    pub unsafe fn set_end(&self, end: Ptr<Node>) { self.m().end = end; }

    #[inline]
    pub unsafe fn node_count(&self) -> usize { self.next_node_id as usize }
}

/// A graph decorator can be used to add behavior to the creation of nodes
/// in a graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphDecorator {
    pub vptr: Ptr<rt::Table>,
}

impl GraphDecorator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(GRAPH_DECORATOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        ((*self.p().cast::<Ptr<GraphDecoratorVtable>>()).decorate)(self.p().raw(), node.raw())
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
    type_info: ptr::null(),
    slots: GraphDecoratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<GraphDecorator>());
        },
        decorate: |p0, p1| rt::pure_virtual(),
    },
},));

rt::derives!(GraphDecorator as ZoneObject);

impl TFGraph {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().start = Ptr::null();
        self.m().end = Ptr::null();
        self.m().mark_max = 0;
        self.m().next_node_id = 0;
        self.m().decorators = ZoneVector::<Ptr<GraphDecorator>>::new(zone);
        self.m().has_simd = false;
        self.m().simd_stores = NodeVector::new(zone);
    }

    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        for decorator in rt::values(self.decorators.begin_mut(), self.decorators.end_mut()) {
            decorator.decorate(node);
        }
    }

    pub unsafe fn add_decorator(&self, decorator: Ptr<GraphDecorator>) {
        self.decorators.push_back_copy(decorator.p());
    }

    pub unsafe fn remove_decorator(&self, decorator: Ptr<GraphDecorator>) {
        let it =
            find::<_, _, *mut GraphDecorator>(self.decorators.begin_mut(), self.decorators.end_mut(), decorator.p());
        // DCHECK(it != decorators.end());
        self.decorators.erase(it);
    }

    /// Factory that checks the input count.
    pub unsafe fn new_node_with_input_count(
        &self,
        op: Ptr<Operator>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
        incomplete: bool,
    ) -> Ptr<Node> {
        let node = self.new_node_unchecked(op, input_count, inputs, incomplete);
        node
    }

    /// Base implementation used by all factory methods.
    pub unsafe fn new_node_unchecked(
        &self,
        op: Ptr<Operator>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
        incomplete: bool,
    ) -> Ptr<Node> {
        let node = Node::make(self.zone(), self.next_node_id(), op, input_count, inputs, incomplete);
        self.decorate(node);
        node
    }

    /// Clone the {node}, and assign a new node id to the copy.
    pub unsafe fn clone_node(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(!node.is_null());
        let clone = Node::clone(self.zone(), self.next_node_id(), node);
        self.decorate(clone);
        clone
    }

    #[inline]
    pub unsafe fn next_node_id(&self) -> u32 {
        // A node's id is internally stored in a bit field using fewer bits than
        // node_id (see Node::IdField). Hence the addition below won't ever overflow.
        rt::dcheck!(self.next_node_id < u32::MAX);
        let v = self.next_node_id;
        self.m().next_node_id = v.wrapping_add(1);
        v
    }

    /// Very simple print API usable in a debugger.
    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<AsRPO>>(t, Ptr::to(&mut AsRPO::new(self.p())));
    }

    pub unsafe fn record_simd_store(&self, store: Ptr<Node>) { self.simd_stores.push_back_copy(store.p()); }

    pub unsafe fn get_simd_store_nodes(&self) -> Ptr<NodeVector> { self.simd_stores.p() }
}
