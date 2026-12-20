// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-context-specialization.cc, src/compiler/js-context-specialization.h

use crate::instance_types;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_maybe::Maybe;
use crate::lib::ostream::{basic_ostream, shl, shl_3};
use crate::lib::string::basic_string;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{StartNode, heap_constant_of, parameter_index_of};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, ContextCellRef, ContextRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef, OptionalRef,
    SourceTextModuleRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_assume_memory_fence_handle_heap_object, make_ref_handle};
use crate::src::compiler::js_operator::{JSOperatorBuilder, context_access_of};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::property_access_builder::PropertyAccessBuilder;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::ostream::{endl, shl_context_ref, shl_string_2};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::contexts::{Context, ContextCellState, ContextField};
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::ostreams::StdoutStream;

/// Pair of a context and its distance from some point of reference.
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
    pub unsafe fn with_context(context_: Handle<Context>, distance_: usize) -> Self {
        Self { context: context_, distance: distance_ }
    }
}

impl New for OuterContext {
    #[inline(always)]
    unsafe fn new() -> Self { OuterContext::new() }
}

/// Specializes a given JSGraph to a given context, potentially constant folding
/// some {load_context_no_cell} nodes or strength reducing some {store_context_no_cell}
/// nodes. Additionally, constant-folds the function parameter if {closure} is
/// given, and constant-folds import.meta loads if the corresponding object
/// already exists.
///
/// The context can be the incoming function context or any outer context
/// thereof, as indicated by {outer}'s {distance}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecialization {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub outer: Maybe<OuterContext>,
    pub closure: MaybeHandle<JSFunction>,
    pub broker: *mut JSHeapBroker,
}

impl JSContextSpecialization {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        outer: Maybe<OuterContext>,
        closure: MaybeHandle<JSFunction>,
    ) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), jsgraph, outer, closure, broker };
        this.base.base.vptr = &raw const JS_CONTEXT_SPECIALIZATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSContextSpecialization".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn outer(this: *const Self) -> Maybe<OuterContext> { (*this).outer }

    #[inline]
    pub unsafe fn closure(this: *const Self) -> MaybeHandle<JSFunction> { (*this).closure }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSContextSpecializationVtable {
    pub destroy: unsafe fn(*mut JSContextSpecialization),
    pub delete: unsafe fn(*mut JSContextSpecialization),
    pub reducer_name: unsafe fn(*const JSContextSpecialization) -> *const i8,
    pub finalize: unsafe fn(*mut JSContextSpecialization),
    pub reduce: unsafe fn(*mut JSContextSpecialization, *mut Node) -> Reduction,
}

pub static JS_CONTEXT_SPECIALIZATION_VTABLE: rt::Const<(rt::VTable<JSContextSpecializationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSContextSpecializationVtable {
            destroy: JSContextSpecialization::destroy,
            delete: |p0| unsafe {
                JSContextSpecialization::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSContextSpecialization::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: JSContextSpecialization::reduce,
        },
    },));

impl JSContextSpecialization {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::Parameter => return Self::reduce_parameter(this, node),
            IrOpcodeValue::JSLoadContextNoCell => return Self::reduce_js_load_context_no_cell(this, node),
            IrOpcodeValue::JSLoadContext => return Self::reduce_js_load_context(this, node),
            IrOpcodeValue::JSStoreContextNoCell => return Self::reduce_js_store_context_no_cell(this, node),
            IrOpcodeValue::JSStoreContext => return Self::reduce_js_store_context(this, node),
            IrOpcodeValue::JSGetImportMeta => return Self::reduce_js_get_import_meta(this, node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_parameter(this: *mut Self, node: *mut Node) -> Reduction {
        let index = parameter_index_of(Node::op(node));
        if index == Linkage::JS_CALL_CLOSURE_PARAM_INDEX {
            // Constant-fold the function parameter {node}.
            let mut function = Handle::<JSFunction>::new();
            if Self::closure(this).to_handle(&raw mut function) {
                let value = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    make_ref_handle::<JSFunction, JSFunctionRef>((*this).broker, function).base.base.base.base,
                    Self::broker(this),
                );
                return AdvancedReducer::replace(value);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn simplify_js_load_context_no_cell(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = context_access_of(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = JSOperatorBuilder::load_context_no_cell(
            JSGraph::javascript((*this).jsgraph),
            new_depth,
            (*access).index(),
            (*access).immutable(),
        );
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn simplify_js_load_context(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = context_access_of(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = JSOperatorBuilder::load_context(JSGraph::javascript((*this).jsgraph), new_depth, (*access).index());
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn simplify_js_store_context_no_cell(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = context_access_of(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = JSOperatorBuilder::store_context_no_cell(
            JSGraph::javascript((*this).jsgraph),
            new_depth,
            (*access).index(),
        );
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn simplify_js_store_context(
        this: *mut Self,
        node: *mut Node,
        new_context: *mut Node,
        new_depth: usize,
    ) -> Reduction {
        let access = context_access_of(Node::op(node));
        if new_depth == (*access).depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = JSOperatorBuilder::store_context(JSGraph::javascript((*this).jsgraph), new_depth, (*access).index());
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }
}

pub unsafe fn is_context_parameter(node: *mut Node) -> bool {
    parameter_index_of(Node::op(node))
        == StartNode::new(NodeProperties::get_value_input(node, 0)).context_parameter_index_maybe_non_standard_layout()
}

/// Given a context {node} and the {distance} from that context to the target
/// context (which we want to read from or store to), try to return a
/// specialization context.  If successful, update {distance} to whatever
/// distance remains from the specialization context.
pub unsafe fn get_specialization_context(
    broker: *mut JSHeapBroker,
    node: *mut Node,
    distance: *mut usize,
    maybe_outer: Maybe<OuterContext>,
) -> OptionalRef<ContextRef> {
    match Node::opcode(node) {
        IrOpcodeValue::HeapConstant => {
            // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
            // the fact that the graph stores handles (and not refs). The assumption
            // is that any handle inserted into the graph is safe to read; but we
            // don't preserve the reason why it is safe to read. Thus we must
            // over-approximate here and assume the existence of a memory fence. In
            // the future, we should consider having the graph store ObjectRefs or
            // ObjectData pointer instead, which would make new ref construction here
            // unnecessary.
            let object = make_ref_assume_memory_fence_handle_heap_object(broker, heap_constant_of(Node::op(node)));
            if ObjectRef::is_context(&raw const object.base) {
                return OptionalRef::from_ref_context_ref(ObjectRef::as_context(&raw const object.base));
            }
        }
        IrOpcodeValue::Parameter => {
            let mut outer = OuterContext::new();
            if Maybe::<OuterContext>::to_ptr_2(&raw const maybe_outer, &raw mut outer)
                && is_context_parameter(node)
                && *distance >= outer.distance
            {
                *distance = (*distance).wrapping_sub(outer.distance);
                return OptionalRef::from_ref_context_ref(make_ref_handle::<Context, ContextRef>(
                    broker,
                    outer.context,
                ));
            }
        }
        _ => {}
    }
    OptionalRef::new()
}

impl JSContextSpecialization {
    pub unsafe fn reduce_js_load_context_no_cell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph as far as possible.
        let context = NodeProperties::get_outer_context(node, &raw mut depth);
        let maybe_concrete = get_specialization_context(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::simplify_js_load_context_no_cell(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 48>(
                                        shl::<StdoutStream, 3>(
                                            shl_context_ref(
                                                shl::<StdoutStream, 28>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"previous value for context \0"),
                                                ),
                                                concrete,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                206,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Self::simplify_js_load_context_no_cell(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        if !(*access).immutable()
            && !CompilationDependencies::depend_on_context_cell_context_ref(
                JSHeapBroker::dependencies(Self::broker(this)),
                concrete,
                (*access).index(),
                ContextCellState::Const,
                Self::broker(this),
            )
        {
            // We found the requested context object but since the context slot is
            // mutable we can only partially reduce the load.
            return Self::simplify_js_load_context_no_cell(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        // This will hold the final value, if we can figure it out.
        let maybe_value = ContextRef::get(&raw const concrete, Self::broker(this), (*access).index() as i32);
        if !maybe_value.has_value() {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 48>(
                                        shl::<StdoutStream, 3>(
                                            shl_context_ref(
                                                shl::<StdoutStream, 14>(
                                                    shl_3::<StdoutStream, usize>(
                                                        shl::<StdoutStream, 12>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"slot value \0"),
                                                        ),
                                                        (*access).index(),
                                                    ),
                                                    rt::literal(b" for context \0"),
                                                ),
                                                concrete,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                227,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Self::simplify_js_load_context_no_cell(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        // Even though the context slot is immutable, the context might have escaped
        // before the function to which it belongs has initialized the slot.
        // We must be conservative and check if the value in the slot is currently
        // the hole or undefined. Only if it is neither of these, can we be sure
        // that it won't change anymore.
        if ObjectRef::is_undefined(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref()))
            || ObjectRef::is_tdz_hole(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref()))
        {
            return Self::simplify_js_load_context_no_cell(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        // Success. The context load can be replaced with the constant.
        let constant =
            JSGraph::constant_no_hole_object_ref((*this).jsgraph, maybe_value.deref_object_ref(), Self::broker(this));
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            constant,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(constant)
    }

    pub unsafe fn reduce_js_load_context(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph as far as possible.
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let context = NodeProperties::get_outer_context(node, &raw mut depth);
        let maybe_concrete = get_specialization_context(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::simplify_js_load_context(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 48>(
                                        shl::<StdoutStream, 3>(
                                            shl_context_ref(
                                                shl::<StdoutStream, 28>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"previous value for context \0"),
                                                ),
                                                concrete,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                272,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Self::simplify_js_load_context(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        let maybe_value = ContextRef::get(&raw const concrete, Self::broker(this), (*access).index() as i32);
        if !maybe_value.to_bool()
            || ObjectRef::is_tdz_hole(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref()))
            || ObjectRef::is_undefined_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut maybe_value.arrow_object_ref(),
            ))
        {
            return Self::simplify_js_load_context(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        if !ObjectRef::is_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref())) {
            // Do a normal context load.
            effect = TFGraph::new_node_node_node_operator_3(
                MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                SimplifiedOperatorBuilder::load_field(
                    JSGraph::simplified((*this).jsgraph),
                    &AccessBuilder::for_context_slot((*access).index()),
                ),
                JSGraph::constant_no_hole_object_ref((*this).jsgraph, concrete.base.base, Self::broker(this)),
                effect,
                control,
            );
            let load = effect;
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, load, effect, control);
            return Reducer::changed(node);
        }
        let slot_ref =
            ObjectRef::as_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref()));
        // TODO(victorgomes): Make depend_on_context_cell return the state instead.
        let state = ContextCellRef::state(&raw const slot_ref);
        match state {
            ContextCellState::Const => {
                let constant = ContextCellRef::tagged_value(&raw const slot_ref, Self::broker(this));
                if !constant.has_value() {
                    return Self::simplify_js_load_context(
                        this,
                        node,
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            concrete.base.base,
                            Self::broker(this),
                        ),
                        depth,
                    );
                }
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    JSGraph::constant_no_hole_object_ref(
                        (*this).jsgraph,
                        constant.deref_object_ref(),
                        Self::broker(this),
                    ),
                    effect,
                    control,
                );
                Reducer::changed(node)
            }
            ContextCellState::Smi => {
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                effect = TFGraph::new_node_node_node_operator_3(
                    MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                    SimplifiedOperatorBuilder::load_field(
                        JSGraph::simplified((*this).jsgraph),
                        &AccessBuilder::for_context_cell_tagged_value(),
                    ),
                    JSGraph::constant_no_hole_object_ref((*this).jsgraph, slot_ref.base.base, Self::broker(this)),
                    effect,
                    control,
                );
                let load = effect;
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, load, effect, control);
                Reducer::changed(node)
            }
            ContextCellState::Int32 => {
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                effect = TFGraph::new_node_node_node_operator_3(
                    MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                    SimplifiedOperatorBuilder::load_field(
                        JSGraph::simplified((*this).jsgraph),
                        &AccessBuilder::for_context_cell_int32_value(),
                    ),
                    JSGraph::constant_no_hole_object_ref((*this).jsgraph, slot_ref.base.base, Self::broker(this)),
                    effect,
                    control,
                );
                let int32_load = effect;
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, int32_load, effect, control);
                Reducer::changed(node)
            }
            ContextCellState::Float64 => {
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                effect = TFGraph::new_node_node_node_operator_3(
                    MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                    SimplifiedOperatorBuilder::load_field(
                        JSGraph::simplified((*this).jsgraph),
                        &AccessBuilder::for_context_cell_float64_value(),
                    ),
                    JSGraph::constant_no_hole_object_ref((*this).jsgraph, slot_ref.base.base, Self::broker(this)),
                    effect,
                    control,
                );
                let double_load = effect;
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, double_load, effect, control);
                Reducer::changed(node)
            }
            ContextCellState::Detached => {
                effect = TFGraph::new_node_node_node_operator_3(
                    MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                    SimplifiedOperatorBuilder::load_field(
                        JSGraph::simplified((*this).jsgraph),
                        &AccessBuilder::for_context_slot((*access).index()),
                    ),
                    JSGraph::constant_no_hole_object_ref((*this).jsgraph, concrete.base.base, Self::broker(this)),
                    effect,
                    control,
                );
                let load = effect;
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, load, effect, control);
                Reducer::changed(node)
            }
        }
    }

    pub unsafe fn reduce_js_store_context_no_cell(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph until we reduce the depth to 0
        // or hit a node that does not have a CreateXYZContext operator.
        let context = NodeProperties::get_outer_context(node, &raw mut depth);
        let maybe_concrete = get_specialization_context(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::simplify_js_store_context_no_cell(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 48>(
                                        shl::<StdoutStream, 3>(
                                            shl_context_ref(
                                                shl::<StdoutStream, 28>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"previous value for context \0"),
                                                ),
                                                concrete,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                370,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Self::simplify_js_store_context_no_cell(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        Self::simplify_js_store_context_no_cell(
            this,
            node,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
            depth,
        )
    }

    pub unsafe fn reduce_js_store_context(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let mut depth = (*access).depth();
        // First walk up the context chain in the graph until we reduce the depth to 0
        // or hit a node that does not have a CreateXYZContext operator.
        let context = NodeProperties::get_outer_context(node, &raw mut depth);
        let value = NodeProperties::get_value_input(node, 0);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let maybe_concrete = get_specialization_context(Self::broker(this), context, &raw mut depth, Self::outer(this));
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return Self::simplify_js_store_context(this, node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = ContextRef::previous(&raw const concrete, Self::broker(this), &raw mut depth);
        if depth > 0 {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 48>(
                                        shl::<StdoutStream, 3>(
                                            shl_context_ref(
                                                shl::<StdoutStream, 28>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"previous value for context \0"),
                                                ),
                                                concrete,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                404,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Self::simplify_js_store_context(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        let maybe_value = ContextRef::get(&raw const concrete, Self::broker(this), (*access).index() as i32);
        if !maybe_value.to_bool()
            || ObjectRef::is_tdz_hole(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref()))
            || ObjectRef::is_undefined_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut maybe_value.arrow_object_ref(),
            ))
        {
            return Self::simplify_js_store_context(
                this,
                node,
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                depth,
            );
        }
        if !ObjectRef::is_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref())) {
            // Do a normal context store.
            let store = TFGraph::new_node_node_effect(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                SimplifiedOperatorBuilder::store_field(
                    JSGraph::simplified(Self::jsgraph(this)),
                    &AccessBuilder::for_context_slot((*access).index()),
                    true,
                ),
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                value,
                effect,
                control,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                store,
                store,
                control.base.to_node_ptr(),
            );
            return Reducer::changed(node);
        }
        let slot_ref =
            ObjectRef::as_context_cell(ArrowOperatorHelper::<ObjectRef>::arrow(&mut maybe_value.arrow_object_ref()));
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        let state = ContextCellRef::state(&raw const slot_ref);
        match state {
            ContextCellState::Const => {
                let constant = ContextCellRef::tagged_value(&raw const slot_ref, Self::broker(this));
                if !constant.has_value()
                    || (ObjectRef::is_string(ArrowOperatorHelper::<ObjectRef>::arrow(&mut constant.arrow_object_ref()))
                        && !ObjectRef::is_internalized_string(ArrowOperatorHelper::<ObjectRef>::arrow(
                            &mut constant.arrow_object_ref(),
                        )))
                {
                    return Self::simplify_js_store_context(
                        this,
                        node,
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            concrete.base.base,
                            Self::broker(this),
                        ),
                        depth,
                    );
                }
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                PropertyAccessBuilder::build_check_value(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    constant.deref_object_ref(),
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    effect.base.to_node_ptr(),
                    effect.base.to_node_ptr(),
                    control.base.to_node_ptr(),
                );
                Reducer::changed(node)
            }
            ContextCellState::Smi => {
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let smi_value = PropertyAccessBuilder::build_check_smi(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    FeedbackSource::new(),
                );
                let smi_store = TFGraph::new_node_node_effect(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::store_field(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::for_context_cell_tagged_value(),
                        true,
                    ),
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), slot_ref.base.base, Self::broker(this)),
                    smi_value,
                    effect,
                    control,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    smi_store,
                    smi_store,
                    control.base.to_node_ptr(),
                );
                Reducer::changed(node)
            }
            ContextCellState::Int32 => {
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let input_number = PropertyAccessBuilder::build_check_number_fits_int32(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    FeedbackSource::new(),
                );
                let double_store = TFGraph::new_node_node_effect(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::store_field(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::for_context_cell_int32_value(),
                        true,
                    ),
                    JSGraph::constant_no_hole_object_ref((*this).jsgraph, slot_ref.base.base, Self::broker(this)),
                    input_number,
                    effect,
                    control,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    double_store,
                    double_store,
                    control.base.to_node_ptr(),
                );
                Reducer::changed(node)
            }
            ContextCellState::Float64 => {
                CompilationDependencies::depend_on_context_cell(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    slot_ref,
                    state,
                );
                let input_number = PropertyAccessBuilder::build_check_number(
                    &raw mut access_builder,
                    value,
                    &raw mut effect,
                    control,
                    FeedbackSource::new(),
                );
                let double_store = TFGraph::new_node_node_effect(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::store_field(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::for_context_cell_float64_value(),
                        true,
                    ),
                    JSGraph::constant_no_hole_object_ref((*this).jsgraph, slot_ref.base.base, Self::broker(this)),
                    input_number,
                    effect,
                    control,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    double_store,
                    double_store,
                    control.base.to_node_ptr(),
                );
                Reducer::changed(node)
            }
            ContextCellState::Detached => {
                let store = TFGraph::new_node_node_effect(
                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                    SimplifiedOperatorBuilder::store_field(
                        JSGraph::simplified(Self::jsgraph(this)),
                        &AccessBuilder::for_context_slot((*access).index()),
                        true,
                    ),
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), concrete.base.base, Self::broker(this)),
                    value,
                    effect,
                    control,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    store,
                    store,
                    control.base.to_node_ptr(),
                );
                Reducer::changed(node)
            }
        }
    }
}

pub unsafe fn get_module_context(
    broker: *mut JSHeapBroker,
    node: *mut Node,
    maybe_context: Maybe<OuterContext>,
) -> OptionalRef<ContextRef> {
    let mut depth: usize = usize::MAX;
    let context = NodeProperties::get_outer_context(node, &raw mut depth);
    let find_context = GetModuleContextClosure { broker };
    match Node::opcode(context) {
        IrOpcodeValue::HeapConstant => {
            // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
            // the fact that the graph stores handles (and not refs). The assumption
            // is that any handle inserted into the graph is safe to read; but we
            // don't preserve the reason why it is safe to read. Thus we must
            // over-approximate here and assume the existence of a memory fence. In
            // the future, we should consider having the graph store ObjectRefs or
            // ObjectData pointer instead, which would make new ref construction here
            // unnecessary.
            let object = make_ref_assume_memory_fence_handle_heap_object(broker, heap_constant_of(Node::op(context)));
            if ObjectRef::is_context(&raw const object.base) {
                return GetModuleContextClosure::call(
                    &raw const find_context,
                    ObjectRef::as_context(&raw const object.base),
                );
            }
        }
        IrOpcodeValue::Parameter => {
            let mut outer = OuterContext::new();
            if Maybe::<OuterContext>::to_ptr_2(&raw const maybe_context, &raw mut outer)
                && is_context_parameter(context)
            {
                return GetModuleContextClosure::call(
                    &raw const find_context,
                    make_ref_handle::<Context, ContextRef>(broker, outer.context),
                );
            }
        }
        _ => {}
    }
    OptionalRef::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetModuleContextClosure {
    pub broker: *mut JSHeapBroker,
}

impl GetModuleContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut c: ContextRef) -> OptionalRef<ContextRef> {
        while MapRef::instance_type(&HeapObjectRef::map(&raw const c.base, (*this).broker))
            != instance_types::MODULE_CONTEXT_TYPE
        {
            let mut depth: usize = 1;
            c = ContextRef::previous(&raw const c, (*this).broker, &raw mut depth);
            if depth != 0 {
                return OptionalRef::new();
            }
        }
        OptionalRef::from_ref_context_ref(c)
    }
}

impl JSContextSpecialization {
    pub unsafe fn reduce_js_get_import_meta(this: *mut Self, node: *mut Node) -> Reduction {
        let maybe_context = get_module_context(Self::broker(this), node, Self::outer(this));
        if !maybe_context.has_value() {
            return Reducer::no_change();
        }
        let context = maybe_context.value();
        let module = ContextRef::get(&raw const context, Self::broker(this), ContextField::EXTENSION_INDEX as i32);
        if !module.has_value() {
            return Reducer::no_change();
        }
        let import_meta = SourceTextModuleRef::import_meta(
            &ObjectRef::as_source_text_module(ArrowOperatorHelper::<ObjectRef>::arrow(&mut module.arrow_object_ref())),
            Self::broker(this),
        );
        if !import_meta.has_value() {
            return Reducer::no_change();
        }
        if ObjectRef::is_the_hole(ArrowOperatorHelper::<ObjectRef>::arrow(&mut import_meta.arrow_object_ref())) {
            // The import.meta object has not yet been created. Let JSGenericLowering
            // replace the operator with a runtime call.
            return Reducer::no_change();
        }
        let import_meta_const = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            import_meta.deref_object_ref(),
            Self::broker(this),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            import_meta_const,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        Reducer::changed(import_meta_const)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }
}
