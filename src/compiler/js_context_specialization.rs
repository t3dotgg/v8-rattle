// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-context-specialization.cc, src/compiler/js-context-specialization.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_maybe::Maybe;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_ContextRef_0, op_shl_StdoutStream_i32_0, op_shl_StdoutStream_string_0,
    op_shl_StdoutStream_usize_0, op_shl_i8_array_ref,
};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{HeapConstantOf, ParameterIndexOf, StartNode};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    ContextCellRef, ContextRef, HeapObjectRef, MapRef, ObjectRef, OptionalRef, OptionalRef_ArrowOperatorHelper,
    SourceTextModuleRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, MakeRefAssumeMemoryFence_HeapObject, MakeRef_Context, MakeRef_JSFunction,
};
use crate::src::compiler::js_operator::{ContextAccessOf, JSOperatorBuilder};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::property_access_builder::PropertyAccessBuilder;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::ostreams::StdoutStream;

impl JSContextSpecialization {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kParameter => return Self::ReduceParameter(this, node),
            IrOpcode::kJSLoadContextNoCell => return Self::ReduceJSLoadContextNoCell(this, node),
            IrOpcode::kJSLoadContext => return Self::ReduceJSLoadContext(this, node),
            IrOpcode::kJSStoreContextNoCell => return Self::ReduceJSStoreContextNoCell(this, node),
            IrOpcode::kJSStoreContext => return Self::ReduceJSStoreContext(this, node),
            IrOpcode::kJSGetImportMeta => return Self::ReduceJSGetImportMeta(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceParameter(this: *mut Self, node: *mut Node) -> Reduction {
        let index = ParameterIndexOf(Node::op(node));
        if index == Linkage::kJSCallClosureParamIndex {
            // Constant-fold the function parameter {node}.
            let mut function = Handle::<JSFunction>::new();
            if Self::closure(this).internal_ToHandle_T_const_64_1503d(&raw mut function) {
                let value = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    MakeRef_JSFunction((*this).broker_, function).base.base.base.base,
                    Self::broker(this),
                );
                return AdvancedReducer::Replace(value);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn SimplifyJSLoadContextNoCell(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::GetContextInput(node) {
            return Reducer::NoChange();
        }
        let op = JSOperatorBuilder::LoadContextNoCell(
            JSGraph::javascript((*this).jsgraph_),
            new_depth,
            (*access).index(),
            (*access).immutable(),
        );
        NodeProperties::ReplaceContextInput(node, new_context);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn SimplifyJSLoadContext(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::GetContextInput(node) {
            return Reducer::NoChange();
        }
        let op = JSOperatorBuilder::LoadContext(JSGraph::javascript((*this).jsgraph_), new_depth, (*access).index());
        NodeProperties::ReplaceContextInput(node, new_context);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn SimplifyJSStoreContextNoCell(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::GetContextInput(node) {
            return Reducer::NoChange();
        }
        let op =
            JSOperatorBuilder::StoreContextNoCell(JSGraph::javascript((*this).jsgraph_), new_depth, (*access).index());
        NodeProperties::ReplaceContextInput(node, new_context);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn SimplifyJSStoreContext(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::GetContextInput(node) {
            return Reducer::NoChange();
        }
        let op = JSOperatorBuilder::StoreContext(JSGraph::javascript((*this).jsgraph_), new_depth, (*access).index());
        NodeProperties::ReplaceContextInput(node, new_context);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }
}

pub unsafe fn IsContextParameter(node: *mut Node) -> bool {
    ParameterIndexOf(Node::op(node))
        == StartNode::new(NodeProperties::GetValueInput(node, 0)).ContextParameterIndex_MaybeNonStandardLayout()
}

// Given a context {node} and the {distance} from that context to the target
// context (which we want to read from or store to), try to return a
// specialization context.  If successful, update {distance} to whatever
// distance remains from the specialization context.
pub unsafe fn GetSpecializationContext(
    broker: *mut JSHeapBroker,
    node: *mut Node,
    distance: *mut usize,
    maybe_outer: Maybe<OuterContext>,
) -> OptionalRef<ContextRef> {
    match Node::opcode(node) {
        IrOpcode::kHeapConstant => {
            // TODO(jgruber,chromium:1209798): Using kAssumeMemoryFence works around
            // the fact that the graph stores handles (and not refs). The assumption
            // is that any handle inserted into the graph is safe to read; but we
            // don't preserve the reason why it is safe to read. Thus we must
            // over-approximate here and assume the existence of a memory fence. In
            // the future, we should consider having the graph store ObjectRefs or
            // ObjectData pointer instead, which would make new ref construction here
            // unnecessary.
            let object = MakeRefAssumeMemoryFence_HeapObject(broker, HeapConstantOf(Node::op(node)));
            if ObjectRef::IsContext(&raw const object.base) {
                return OptionalRef::<ContextRef>::new_ContextRef(ObjectRef::AsContext(&raw const object.base));
            }
        }
        IrOpcode::kParameter => {
            let mut outer = OuterContext::new();
            if Maybe::<OuterContext>::v8_To_T_const_14235(&raw const maybe_outer, &raw mut outer)
                && IsContextParameter(node)
                && *distance >= outer.distance
            {
                *distance = (*distance).wrapping_sub(outer.distance);
                return OptionalRef::<ContextRef>::new_ContextRef(MakeRef_Context(broker, outer.context));
            }
        }
        _ => {}
    }
    OptionalRef::<ContextRef>::new()
}

impl JSContextSpecialization {
    pub unsafe fn ReduceJSLoadContextNoCell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph as far as possible.
        let context = NodeProperties::GetOuterContext(node, &raw mut depth);
        let maybe_concrete = GetSpecializationContext(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::SimplifyJSLoadContextNoCell(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.compiler_value_const_d41bc();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 48>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_ContextRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 28>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"previous value for context ".as_ptr() as *const [i8; 28],
                                                ),
                                                concrete,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-context-specialization.cc".as_ptr() as *const [i8; 48],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                206,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Self::SimplifyJSLoadContextNoCell(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        if !(*access).immutable()
            && !CompilationDependencies::DependOnContextCell_ContextRef(
                JSHeapBroker::dependencies(Self::broker(this)),
                concrete,
                (*access).index(),
                ContextCell::kConst,
                Self::broker(this),
            )
        {
            // We found the requested context object but since the context slot is
            // mutable we can only partially reduce the load.
            return Self::SimplifyJSLoadContextNoCell(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        // This will hold the final value, if we can figure it out.
        let maybe_value = ContextRef::get(&raw const concrete, Self::broker(this), (*access).index() as i32);
        if !maybe_value.has_value() {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, string);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 48>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_ContextRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 14>(
                                                    op_shl_StdoutStream_usize_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 12>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_3.live(), {
                                                                    JSHeapBroker::Trace(t_4.p(), Self::broker(this));
                                                                    t_4.live()
                                                                }),
                                                                c"Missing ".as_ptr() as *const [i8; 9],
                                                            ),
                                                            c"slot value ".as_ptr() as *const [i8; 12],
                                                        ),
                                                        (*access).index(),
                                                    ),
                                                    c" for context ".as_ptr() as *const [i8; 14],
                                                ),
                                                concrete,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-context-specialization.cc".as_ptr() as *const [i8; 48],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                227,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Self::SimplifyJSLoadContextNoCell(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        // Even though the context slot is immutable, the context might have escaped
        // before the function to which it belongs has initialized the slot.
        // We must be conservative and check if the value in the slot is currently
        // the hole or undefined. Only if it is neither of these, can we be sure
        // that it won't change anymore.
        if ObjectRef::IsUndefined(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_value.compiler_op_arrow_const_e4f7d(),
        )) || ObjectRef::IsTdzHole(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_value.compiler_op_arrow_const_e4f7d(),
        )) {
            return Self::SimplifyJSLoadContextNoCell(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        // Success. The context load can be replaced with the constant.
        let constant = JSGraph::ConstantNoHole_ObjectRef(
            (*this).jsgraph_,
            maybe_value.compiler_op_deref_const_636c6(),
            Self::broker(this),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            constant,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(constant)
    }

    pub unsafe fn ReduceJSLoadContext(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph as far as possible.
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let context = NodeProperties::GetOuterContext(node, &raw mut depth);
        let maybe_concrete = GetSpecializationContext(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::SimplifyJSLoadContext(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.compiler_value_const_d41bc();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 48>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_ContextRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 28>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"previous value for context ".as_ptr() as *const [i8; 28],
                                                ),
                                                concrete,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-context-specialization.cc".as_ptr() as *const [i8; 48],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                272,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Self::SimplifyJSLoadContext(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        let maybe_value = ContextRef::get(&raw const concrete, Self::broker(this), (*access).index() as i32);
        if !maybe_value.to_bool()
            || ObjectRef::IsTdzHole(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut maybe_value.compiler_op_arrow_const_e4f7d(),
            ))
            || ObjectRef::IsUndefinedContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut maybe_value.compiler_op_arrow_const_e4f7d(),
            ))
        {
            return Self::SimplifyJSLoadContext(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        if !ObjectRef::IsContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_value.compiler_op_arrow_const_e4f7d(),
        )) {
            // Do a normal context load.
            let load: *mut Node = {
                let mut t_3 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                    SimplifiedOperatorBuilder::LoadField(JSGraph::simplified((*this).jsgraph_), {
                        t_3 = AccessBuilder::ForContextSlot((*access).index());
                        &raw const t_3
                    }),
                    JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, concrete.base.base, Self::broker(this)),
                    effect,
                    control,
                );
                effect
            };
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, load, effect, control);
            return Reducer::Changed(node);
        }
        let slot_ref = ObjectRef::AsContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_value.compiler_op_arrow_const_e4f7d(),
        ));
        // TODO(victorgomes): Make DependOnContextCell return the state instead.
        let state = ContextCellRef::state(&raw const slot_ref);
        match state {
            ContextCell::kConst => {
                let constant = ContextCellRef::tagged_value(&raw const slot_ref, Self::broker(this));
                if !constant.has_value() {
                    return Self::SimplifyJSLoadContext(
                        this,
                        node,
                        JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                        depth,
                    );
                }
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    JSGraph::ConstantNoHole_ObjectRef(
                        (*this).jsgraph_,
                        constant.compiler_op_deref_const_636c6(),
                        Self::broker(this),
                    ),
                    effect,
                    control,
                );
                return Reducer::Changed(node);
            }
            ContextCell::kSmi => {
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let load: *mut Node = {
                    let mut t_4 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        SimplifiedOperatorBuilder::LoadField(JSGraph::simplified((*this).jsgraph_), {
                            t_4 = AccessBuilder::ForContextCellTaggedValue();
                            &raw const t_4
                        }),
                        JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, slot_ref.base.base, Self::broker(this)),
                        effect,
                        control,
                    );
                    effect
                };
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, load, effect, control);
                return Reducer::Changed(node);
            }
            ContextCell::kInt32 => {
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let int32_load: *mut Node = {
                    let mut t_5 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        SimplifiedOperatorBuilder::LoadField(JSGraph::simplified((*this).jsgraph_), {
                            t_5 = AccessBuilder::ForContextCellInt32Value();
                            &raw const t_5
                        }),
                        JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, slot_ref.base.base, Self::broker(this)),
                        effect,
                        control,
                    );
                    effect
                };
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, int32_load, effect, control);
                return Reducer::Changed(node);
            }
            ContextCell::kFloat64 => {
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let double_load: *mut Node = {
                    let mut t_6 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        SimplifiedOperatorBuilder::LoadField(JSGraph::simplified((*this).jsgraph_), {
                            t_6 = AccessBuilder::ForContextCellFloat64Value();
                            &raw const t_6
                        }),
                        JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, slot_ref.base.base, Self::broker(this)),
                        effect,
                        control,
                    );
                    effect
                };
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, double_load, effect, control);
                return Reducer::Changed(node);
            }
            ContextCell::kDetached => {
                let load: *mut Node = {
                    let mut t_7 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        SimplifiedOperatorBuilder::LoadField(JSGraph::simplified((*this).jsgraph_), {
                            t_7 = AccessBuilder::ForContextSlot((*access).index());
                            &raw const t_7
                        }),
                        JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, concrete.base.base, Self::broker(this)),
                        effect,
                        control,
                    );
                    effect
                };
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, load, effect, control);
                return Reducer::Changed(node);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReduceJSStoreContextNoCell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph until we reduce the depth to 0
        // or hit a node that does not have a CreateXYZContext operator.
        let context = NodeProperties::GetOuterContext(node, &raw mut depth);
        let maybe_concrete = GetSpecializationContext(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::SimplifyJSStoreContextNoCell(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.compiler_value_const_d41bc();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 48>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_ContextRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 28>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"previous value for context ".as_ptr() as *const [i8; 28],
                                                ),
                                                concrete,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-context-specialization.cc".as_ptr() as *const [i8; 48],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                370,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Self::SimplifyJSStoreContextNoCell(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        Self::SimplifyJSStoreContextNoCell(
            this,
            node,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
            depth,
        )
    }

    pub unsafe fn ReduceJSStoreContext(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ContextAccessOf(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph until we reduce the depth to 0
        // or hit a node that does not have a CreateXYZContext operator.
        let context = NodeProperties::GetOuterContext(node, &raw mut depth);
        let value = NodeProperties::GetValueInput(node, 0);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        let maybe_concrete = GetSpecializationContext(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::SimplifyJSStoreContext(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.compiler_value_const_d41bc();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 48>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_ContextRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 28>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"previous value for context ".as_ptr() as *const [i8; 28],
                                                ),
                                                concrete,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-context-specialization.cc".as_ptr() as *const [i8; 48],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                404,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Self::SimplifyJSStoreContext(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        let maybe_value = ContextRef::get(&raw const concrete, Self::broker(this), (*access).index() as i32);
        if !maybe_value.to_bool()
            || ObjectRef::IsTdzHole(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut maybe_value.compiler_op_arrow_const_e4f7d(),
            ))
            || ObjectRef::IsUndefinedContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut maybe_value.compiler_op_arrow_const_e4f7d(),
            ))
        {
            return Self::SimplifyJSStoreContext(
                this,
                node,
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        if !ObjectRef::IsContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_value.compiler_op_arrow_const_e4f7d(),
        )) {
            // Do a normal context store.
            let store = TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                SimplifiedOperatorBuilder::StoreField(
                    JSGraph::simplified(Self::jsgraph(this)),
                    &AccessBuilder::ForContextSlot((*access).index()),
                    true,
                ),
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                value,
                effect,
                control,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                store,
                store,
                control.base.to_Node_ptr(),
            );
            return Reducer::Changed(node);
        }
        let slot_ref = ObjectRef::AsContextCell(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_value.compiler_op_arrow_const_e4f7d(),
        ));
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        let state = ContextCellRef::state(&raw const slot_ref);
        match state {
            ContextCell::kConst => {
                let constant = ContextCellRef::tagged_value(&raw const slot_ref, Self::broker(this));
                if !constant.has_value()
                    || (ObjectRef::IsString(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut constant.compiler_op_arrow_const_e4f7d(),
                    )) && !ObjectRef::IsInternalizedString(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut constant.compiler_op_arrow_const_e4f7d(),
                    )))
                {
                    return Self::SimplifyJSStoreContext(
                        this,
                        node,
                        JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                        depth,
                    );
                }
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                PropertyAccessBuilder::BuildCheckValue(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    constant.compiler_op_deref_const_636c6(),
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    effect.base.to_Node_ptr(),
                    effect.base.to_Node_ptr(),
                    control.base.to_Node_ptr(),
                );
                return Reducer::Changed(node);
            }
            ContextCell::kSmi => {
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let smi_value = PropertyAccessBuilder::BuildCheckSmi(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    FeedbackSource::new(),
                );
                let smi_store = TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::StoreField(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::ForContextCellTaggedValue(),
                        true,
                    ),
                    JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), slot_ref.base.base, Self::broker(this)),
                    smi_value,
                    effect,
                    control,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    smi_store,
                    smi_store,
                    control.base.to_Node_ptr(),
                );
                return Reducer::Changed(node);
            }
            ContextCell::kInt32 => {
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let input_number = PropertyAccessBuilder::BuildCheckNumberFitsInt32(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    FeedbackSource::new(),
                );
                let double_store = TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::StoreField(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::ForContextCellInt32Value(),
                        true,
                    ),
                    JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, slot_ref.base.base, Self::broker(this)),
                    input_number,
                    effect,
                    control,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    double_store,
                    double_store,
                    control.base.to_Node_ptr(),
                );
                return Reducer::Changed(node);
            }
            ContextCell::kFloat64 => {
                CompilationDependencies::DependOnContextCell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let input_number = PropertyAccessBuilder::BuildCheckNumber(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    FeedbackSource::new(),
                );
                let double_store = TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::StoreField(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::ForContextCellFloat64Value(),
                        true,
                    ),
                    JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph_, slot_ref.base.base, Self::broker(this)),
                    input_number,
                    effect,
                    control,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    double_store,
                    double_store,
                    control.base.to_Node_ptr(),
                );
                return Reducer::Changed(node);
            }
            ContextCell::kDetached => {
                let store = TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::StoreField(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::ForContextSlot((*access).index()),
                        true,
                    ),
                    JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                    value,
                    effect,
                    control,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    store,
                    store,
                    control.base.to_Node_ptr(),
                );
                return Reducer::Changed(node);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn GetModuleContext(
    broker: *mut JSHeapBroker,
    node: *mut Node,
    maybe_context: Maybe<OuterContext>,
) -> OptionalRef<ContextRef> {
    let mut depth: usize = usize::MAX;
    let context = NodeProperties::GetOuterContext(node, &raw mut depth);
    let find_context = GetModuleContext_Lambda { broker };
    match Node::opcode(context) {
        IrOpcode::kHeapConstant => {
            // TODO(jgruber,chromium:1209798): Using kAssumeMemoryFence works around
            // the fact that the graph stores handles (and not refs). The assumption
            // is that any handle inserted into the graph is safe to read; but we
            // don't preserve the reason why it is safe to read. Thus we must
            // over-approximate here and assume the existence of a memory fence. In
            // the future, we should consider having the graph store ObjectRefs or
            // ObjectData pointer instead, which would make new ref construction here
            // unnecessary.
            let object = MakeRefAssumeMemoryFence_HeapObject(broker, HeapConstantOf(Node::op(context)));
            if ObjectRef::IsContext(&raw const object.base) {
                return GetModuleContext_Lambda::call(
                    &raw const find_context,
                    ObjectRef::AsContext(&raw const object.base),
                );
            }
        }
        IrOpcode::kParameter => {
            let mut outer = OuterContext::new();
            if Maybe::<OuterContext>::v8_To_T_const_14235(&raw const maybe_context, &raw mut outer)
                && IsContextParameter(context)
            {
                return GetModuleContext_Lambda::call(&raw const find_context, MakeRef_Context(broker, outer.context));
            }
        }
        _ => {}
    }
    OptionalRef::<ContextRef>::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetModuleContext_Lambda {
    pub broker: *mut JSHeapBroker,
}

impl GetModuleContext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut c: ContextRef) -> OptionalRef<ContextRef> {
        while MapRef::instance_type(&HeapObjectRef::map(&raw const c.base, (*this).broker))
            != instance_types::MODULE_CONTEXT_TYPE
        {
            let mut depth: usize = 1;
            c = ContextRef::previous(&raw const c, (*this).broker, &raw mut depth);
            if depth != 0 {
                return OptionalRef::<ContextRef>::new();
            }
        }
        OptionalRef::<ContextRef>::new_ContextRef(c)
    }
}

impl JSContextSpecialization {
    pub unsafe fn ReduceJSGetImportMeta(this: *mut Self, node: *mut Node) -> Reduction {
        let maybe_context = GetModuleContext(Self::broker(this), node, Self::outer(this));
        if !maybe_context.has_value() {
            return Reducer::NoChange();
        }
        let context = maybe_context.compiler_value_const_d41bc();
        let module = ContextRef::get(&raw const context, Self::broker(this), Context::EXTENSION_INDEX as i32);
        if !module.has_value() {
            return Reducer::NoChange();
        }
        let import_meta = SourceTextModuleRef::import_meta(
            &ObjectRef::AsSourceTextModule(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut module.compiler_op_arrow_const_e4f7d(),
            )),
            Self::broker(this),
        );
        if !import_meta.has_value() {
            return Reducer::NoChange();
        }
        if ObjectRef::IsTheHole(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut import_meta.compiler_op_arrow_const_e4f7d(),
        )) {
            // The import.meta object has not yet been created. Let JSGenericLowering
            // replace the operator with a runtime call.
            return Reducer::NoChange();
        }
        let import_meta_const = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            import_meta.compiler_op_deref_const_636c6(),
            Self::broker(this),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            import_meta_const,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        Reducer::Changed(import_meta_const)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }
}

// Pair of a context and its distance from some point of reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OuterContext {
    pub context: Handle<Context>,
    pub distance: usize,
}

impl OuterContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { context: Handle::<Context>::new(), distance: 0 } }

    #[inline]
    pub unsafe fn new_Handle_Context(context_: Handle<Context>, distance_: usize) -> Self {
        Self { context: context_, distance: distance_ }
    }
}

// Specializes a given JSGraph to a given context, potentially constant folding
// some {LoadContextNoCell} nodes or strength reducing some {StoreContextNoCell}
// nodes. Additionally, constant-folds the function parameter if {closure} is
// given, and constant-folds import.meta loads if the corresponding object
// already exists.
//
// The context can be the incoming function context or any outer context
// thereof, as indicated by {outer}'s {distance}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecialization {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub outer_: Maybe<OuterContext>,
    pub closure_: MaybeHandle<JSFunction>,
    pub broker_: *mut JSHeapBroker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecialization_vtable {
    pub destroy: unsafe fn(*mut JSContextSpecialization),
    pub delete: unsafe fn(*mut JSContextSpecialization),
    pub reducer_name: unsafe fn(*const JSContextSpecialization) -> *const i8,
    pub Finalize: unsafe fn(*mut JSContextSpecialization),
    pub Reduce: unsafe fn(*mut JSContextSpecialization, *mut Node) -> Reduction,
}

pub static JSContextSpecialization_VTABLE: rt::Const<(rt::VTable<JSContextSpecialization_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSContextSpecialization_vtable {
            destroy: JSContextSpecialization::dtor,
            delete: |p0| unsafe {
                JSContextSpecialization::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSContextSpecialization::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: JSContextSpecialization::Reduce,
        },
    },));

impl JSContextSpecialization {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        outer: Maybe<OuterContext>,
        closure: MaybeHandle<JSFunction>,
    ) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            jsgraph_: jsgraph,
            outer_: outer,
            closure_: closure,
            broker_: broker,
        };
        this.base.base.vptr = &raw const JSContextSpecialization_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSContextSpecialization".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn outer(this: *const Self) -> Maybe<OuterContext> { (*this).outer_ }

    #[inline]
    pub unsafe fn closure(this: *const Self) -> MaybeHandle<JSFunction> { (*this).closure_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
