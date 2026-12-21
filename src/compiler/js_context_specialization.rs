// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-context-specialization.cc, src/compiler/js-context-specialization.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_maybe::{Maybe, New};
use crate::lib::ostream::{ostream, shl, shl_2};
use crate::lib::string::string;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{StartNode, heap_constant_of, parameter_index_of};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{ContextRef, JSFunctionRef, OptionalContextRef};
use crate::src::compiler::js_create_lowering::JSCreateLowering;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, make_ref_assume_memory_fence_handle_heap_object, make_ref_handle, trace_broker_missing,
};
use crate::src::compiler::js_operator::{context_access_of, create_function_context_parameters_of};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::property_access_builder::PropertyAccessBuilder;
use crate::src::copies::lib::ostream::{endl_plain, shl_context_ref, shl_string_2};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::contexts::{Context, ContextCellState, ContextField};
use crate::src::objects::function_kind::is_derived_constructor;
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::ostreams::StdoutStream;
use rt::{Place as _, Ptr, Text as _};

/// Pair of a context and its distance from some point of reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OuterContext {
    pub context: Handle_2<Context>,
    pub distance: usize,
}

impl OuterContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { context: Handle_2::new(), distance: 0 } }

    #[inline]
    pub unsafe fn with_context(context_: Handle_2<Context>, distance_: usize) -> Self {
        Self { context: context_, distance: distance_ }
    }
}

rt::forward!(OuterContext as New: new() -> Self = Self::new);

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
    pub jsgraph: Ptr<JSGraph>,
    pub outer: Maybe<OuterContext>,
    pub closure: MaybeHandle<JSFunction>,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!(JSContextSpecialization, base: AdvancedReducer);

impl JSContextSpecialization {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn new(
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        outer: Maybe<OuterContext>,
        closure: MaybeHandle<JSFunction>,
    ) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), jsgraph, outer, closure, broker };
        this.vptr = Ptr::new(rt::table!(JS_CONTEXT_SPECIALIZATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSContextSpecialization".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn outer(&self) -> Maybe<OuterContext> { self.outer }

    #[inline]
    pub unsafe fn closure(&self) -> MaybeHandle<JSFunction> { self.closure }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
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
        type_info: ptr::null(),
        slots: JSContextSpecializationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl JSContextSpecialization {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::Parameter => return self.reduce_parameter(node),
            IrOpcodeValue::JSLoadContextNoCell => return self.reduce_js_load_context_no_cell(node),
            IrOpcodeValue::JSLoadContext => return self.reduce_js_load_context(node),
            IrOpcodeValue::JSStoreContextNoCell => return self.reduce_js_store_context_no_cell(node),
            IrOpcodeValue::JSStoreContext => return self.reduce_js_store_context(node),
            IrOpcodeValue::JSGetImportMeta => return self.reduce_js_get_import_meta(node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_parameter(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Parameter));
        let index = parameter_index_of(node.op());
        if index == Linkage::JS_CALL_CLOSURE_PARAM_INDEX {
            // Constant-fold the function parameter {node}.
            let mut function = Handle_2::<JSFunction>::new();
            if self.closure().to_handle(function.p()) {
                let value = self.jsgraph().constant_no_hole_object_ref(
                    make_ref_handle::<_, JSFunctionRef>(self.broker, function).base.base.base.base,
                    self.broker(),
                );
                return AdvancedReducer::replace(value);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn simplify_js_load_context_no_cell(
        &self,
        node: Ptr<Node>,
        new_context: Ptr<Node>,
        new_depth: usize,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadContextNoCell));
        let access = context_access_of(node.op());
        rt::dcheck!(new_depth <= access.depth());
        if new_depth == access.depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = self.jsgraph.javascript().load_context_no_cell(new_depth, access.index(), access.immutable());
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn simplify_js_load_context(
        &self,
        node: Ptr<Node>,
        new_context: Ptr<Node>,
        new_depth: usize,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadContext));
        let access = context_access_of(node.op());
        rt::dcheck!(new_depth <= access.depth());
        if new_depth == access.depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = self.jsgraph.javascript().load_context(new_depth, access.index());
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn simplify_js_store_context_no_cell(
        &self,
        node: Ptr<Node>,
        new_context: Ptr<Node>,
        new_depth: usize,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreContextNoCell));
        let access = context_access_of(node.op());
        rt::dcheck!(new_depth <= access.depth());
        if new_depth == access.depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = self.jsgraph.javascript().store_context_no_cell(new_depth, access.index());
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn simplify_js_store_context(
        &self,
        node: Ptr<Node>,
        new_context: Ptr<Node>,
        new_depth: usize,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreContext));
        let access = context_access_of(node.op());
        rt::dcheck!(new_depth <= access.depth());
        if new_depth == access.depth() && new_context == NodeProperties::get_context_input(node) {
            return Reducer::no_change();
        }
        let op = self.jsgraph.javascript().store_context(new_depth, access.index());
        NodeProperties::replace_context_input(node, new_context);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }
}

/// Whether the slots of {context} are known not to have a ContextCell. A cell
/// gets into a slot in two ways: the builtin that makes a context leaves an
/// UndefinedContextCell in it, which the first store replaces, or a store
/// initializes a slot that has the hole. JSCreateLowering fills the slots of the
/// contexts that it allocates with undefined. A slot that has the hole is
/// initialized by the function that made the context, that is, by the code that
/// we generate here, which stores plain values. The only exception is `this` of
/// a derived constructor: an arrow function can call super().
pub unsafe fn has_no_context_cells(context: Ptr<Node>) -> bool {
    if !matches!(context.opcode(), IrOpcodeValue::JSCreateFunctionContext) {
        return false;
    }
    let parameters = create_function_context_parameters_of(context.op());
    JSCreateLowering::can_allocate_function_context_inline(parameters.slot_count())
        && !is_derived_constructor(parameters.scope_info().function_kind())
}

// DCHECK_EQ(IrOpcode::Parameter, node->opcode());
pub unsafe fn is_context_parameter(node: Ptr<Node>) -> bool {
    parameter_index_of(node.op())
        == StartNode::new(NodeProperties::get_value_input(node, 0)).context_parameter_index_maybe_non_standard_layout()
}

/// Given a context {node} and the {distance} from that context to the target
/// context (which we want to read from or store to), try to return a
/// specialization context.  If successful, update {distance} to whatever
/// distance remains from the specialization context.
pub unsafe fn get_specialization_context(
    broker: Ptr<JSHeapBroker>,
    node: Ptr<Node>,
    distance: Ptr<usize>,
    maybe_outer: Maybe<OuterContext>,
) -> OptionalContextRef {
    match node.opcode() {
        IrOpcodeValue::HeapConstant => {
            // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
            // the fact that the graph stores handles (and not refs). The assumption
            // is that any handle inserted into the graph is safe to read; but we
            // don't preserve the reason why it is safe to read. Thus we must
            // over-approximate here and assume the existence of a memory fence. In
            // the future, we should consider having the graph store ObjectRefs or
            // ObjectData pointer instead, which would make new ref construction here
            // unnecessary.
            let object = make_ref_assume_memory_fence_handle_heap_object(broker, heap_constant_of(node.op()));
            if object.is_context() {
                return OptionalContextRef::from_ref_context_ref(object.as_context());
            }
        }
        IrOpcodeValue::Parameter => {
            let mut outer = OuterContext::new();
            if maybe_outer.to_ptr(outer.p()) && is_context_parameter(node) && *distance >= outer.distance {
                *distance.m() = (*distance).wrapping_sub(outer.distance);
                return OptionalContextRef::from_ref_context_ref(make_ref_handle(broker, outer.context));
            }
        }
        _ => {}
    }
    OptionalContextRef::new()
}

impl JSContextSpecialization {
    pub unsafe fn reduce_js_load_context_no_cell(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadContextNoCell));
        let access = context_access_of(node.op());
        let mut depth = access.depth();
        // First walk up the context chain in the graph as far as possible.
        let context = NodeProperties::get_outer_context(node, depth.p());
        let maybe_concrete = get_specialization_context(self.broker(), context, depth.p(), self.outer());
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return self.simplify_js_load_context_no_cell(node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = concrete.previous(self.broker(), depth.p());
        if depth > 0 {
            trace_broker_missing!(self.broker(), concrete, 224);
            return self.simplify_js_load_context_no_cell(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        if !access.immutable()
            && !self.broker().dependencies().depend_on_context_cell_context_ref(
                concrete,
                access.index(),
                ContextCellState::Const,
                self.broker(),
            )
        {
            // We found the requested context object but since the context slot is
            // mutable we can only partially reduce the load.
            return self.simplify_js_load_context_no_cell(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        // This will hold the final value, if we can figure it out.
        let maybe_value = concrete.get(self.broker(), access.index() as i32);
        if !maybe_value.has_value() {
            if self.broker().tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker().trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 48>(
                                shl::<_, 3>(
                                    shl_context_ref(
                                        shl::<_, 14>(
                                            shl_2(
                                                shl::<_, 12>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"slot value \0")),
                                                ),
                                                access.index(),
                                            ),
                                            Ptr::new(rt::literal(b" for context \0")),
                                        ),
                                        concrete,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/js-context-specialization.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        245,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return self.simplify_js_load_context_no_cell(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        // Even though the context slot is immutable, the context might have escaped
        // before the function to which it belongs has initialized the slot.
        // We must be conservative and check if the value in the slot is currently
        // the hole or undefined. Only if it is neither of these, can we be sure
        // that it won't change anymore.
        if Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_undefined()
            || Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_tdz_hole()
        {
            return self.simplify_js_load_context_no_cell(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        // Success. The context load can be replaced with the constant.
        let constant = self.jsgraph.constant_no_hole_object_ref(maybe_value.deref_object_ref(), self.broker());
        self.replace_with_value(node, constant, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(constant)
    }

    pub unsafe fn reduce_js_load_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadContext));
        let access = context_access_of(node.op());
        rt::dcheck!(!access.immutable());
        let mut depth = access.depth();
        // First walk up the context chain in the graph as far as possible.
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let context = NodeProperties::get_outer_context(node, depth.p());
        let maybe_concrete = get_specialization_context(self.broker(), context, depth.p(), self.outer());
        if !maybe_concrete.has_value() {
            if depth == 0 && has_no_context_cells(context) {
                // Do a normal context load.
                effect = self.jsgraph().graph().new_node_with_3_nodes(
                    self.jsgraph()
                        .simplified()
                        .load_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index()))),
                    context,
                    effect,
                    control,
                );
                let load = effect;
                self.replace_with_value(node, load, effect, control);
                return Reducer::changed(node);
            }
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return self.simplify_js_load_context(node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = concrete.previous(self.broker(), depth.p());
        if depth > 0 {
            trace_broker_missing!(self.broker(), concrete, 299);
            return self.simplify_js_load_context(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        let maybe_value = concrete.get(self.broker(), access.index() as i32);
        if !maybe_value.to_bool()
            || Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_tdz_hole()
            || Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_undefined_context_cell()
        {
            return self.simplify_js_load_context(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        if !Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_context_cell() {
            // Do a normal context load.
            effect = self.jsgraph.graph().new_node_with_3_nodes(
                self.jsgraph.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index()))),
                self.jsgraph.constant_no_hole_object_ref(concrete.base.base, self.broker()),
                effect,
                control,
            );
            let load = effect;
            self.replace_with_value(node, load, effect, control);
            return Reducer::changed(node);
        }
        // DCHECK(concrete.object()->has_context_cells());
        let slot_ref = Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().as_context_cell();
        // TODO(victorgomes): Make depend_on_context_cell return the state instead.
        let state = slot_ref.state();
        match state {
            ContextCellState::Const => {
                let constant = slot_ref.tagged_value(self.broker());
                if !constant.has_value() {
                    return self.simplify_js_load_context(
                        node,
                        self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                        depth,
                    );
                }
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                self.replace_with_value(
                    node,
                    self.jsgraph.constant_no_hole_object_ref(constant.deref_object_ref(), self.broker()),
                    effect,
                    control,
                );
                Reducer::changed(node)
            }
            ContextCellState::Smi => {
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                effect = self.jsgraph.graph().new_node_with_3_nodes(
                    self.jsgraph.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_cell_tagged_value())),
                    self.jsgraph.constant_no_hole_object_ref(slot_ref.base.base, self.broker()),
                    effect,
                    control,
                );
                let load = effect;
                self.replace_with_value(node, load, effect, control);
                Reducer::changed(node)
            }
            ContextCellState::Int32 => {
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                effect = self.jsgraph.graph().new_node_with_3_nodes(
                    self.jsgraph.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_cell_int32_value())),
                    self.jsgraph.constant_no_hole_object_ref(slot_ref.base.base, self.broker()),
                    effect,
                    control,
                );
                let int32_load = effect;
                self.replace_with_value(node, int32_load, effect, control);
                Reducer::changed(node)
            }
            ContextCellState::Float64 => {
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                effect = self.jsgraph.graph().new_node_with_3_nodes(
                    self.jsgraph.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_cell_float64_value())),
                    self.jsgraph.constant_no_hole_object_ref(slot_ref.base.base, self.broker()),
                    effect,
                    control,
                );
                let double_load = effect;
                self.replace_with_value(node, double_load, effect, control);
                Reducer::changed(node)
            }
            ContextCellState::Detached => {
                effect = self.jsgraph.graph().new_node_with_3_nodes(
                    self.jsgraph.simplified().load_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index()))),
                    self.jsgraph.constant_no_hole_object_ref(concrete.base.base, self.broker()),
                    effect,
                    control,
                );
                let load = effect;
                self.replace_with_value(node, load, effect, control);
                Reducer::changed(node)
            }
        }
    }

    pub unsafe fn reduce_js_store_context_no_cell(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreContextNoCell));
        let access = context_access_of(node.op());
        let mut depth = access.depth();
        // First walk up the context chain in the graph until we reduce the depth to 0
        // or hit a node that does not have a CreateXYZContext operator.
        let context = NodeProperties::get_outer_context(node, depth.p());
        let maybe_concrete = get_specialization_context(self.broker(), context, depth.p(), self.outer());
        if !maybe_concrete.has_value() {
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return self.simplify_js_store_context_no_cell(node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = concrete.previous(self.broker(), depth.p());
        if depth > 0 {
            trace_broker_missing!(self.broker(), concrete, 397);
            return self.simplify_js_store_context_no_cell(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        self.simplify_js_store_context_no_cell(
            node,
            self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
            depth,
        )
    }

    pub unsafe fn reduce_js_store_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStoreContext));
        let access = context_access_of(node.op());
        let mut depth = access.depth();
        // First walk up the context chain in the graph until we reduce the depth to 0
        // or hit a node that does not have a CreateXYZContext operator.
        let context = NodeProperties::get_outer_context(node, depth.p());
        let value = NodeProperties::get_value_input(node, 0);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let maybe_concrete = get_specialization_context(self.broker(), context, depth.p(), self.outer());
        if !maybe_concrete.has_value() {
            if depth == 0 && has_no_context_cells(context) {
                // Do a normal context store.
                let store = self.jsgraph().graph().new_node_node_effect(
                    self.jsgraph()
                        .simplified()
                        .store_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index())), true),
                    context,
                    value,
                    effect,
                    control,
                );
                self.replace_with_value(node, store, store, control.to_node_ptr());
                return Reducer::changed(node);
            }
            // We do not have a concrete context object, so we can only partially reduce
            // the load by folding-in the outer context node.
            return self.simplify_js_store_context(node, context, depth);
        }
        // Now walk up the concrete context chain for the remaining depth.
        let mut concrete = maybe_concrete.value();
        concrete = concrete.previous(self.broker(), depth.p());
        if depth > 0 {
            trace_broker_missing!(self.broker(), concrete, 440);
            return self.simplify_js_store_context(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        let maybe_value = concrete.get(self.broker(), access.index() as i32);
        if !maybe_value.to_bool()
            || Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_tdz_hole()
            || Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_undefined_context_cell()
        {
            return self.simplify_js_store_context(
                node,
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                depth,
            );
        }
        if !Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().is_context_cell() {
            // Do a normal context store.
            let store = self.jsgraph().graph().new_node_node_effect(
                self.jsgraph()
                    .simplified()
                    .store_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index())), true),
                self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                value,
                effect,
                control,
            );
            self.replace_with_value(node, store, store, control.to_node_ptr());
            return Reducer::changed(node);
        }
        // DCHECK(concrete.object()->has_context_cells());
        let slot_ref = Ptr::to(&mut maybe_value.arrow_object_ref()).arrow().as_context_cell();
        let access_builder = PropertyAccessBuilder::new(self.jsgraph(), self.broker());
        let state = slot_ref.state();
        match state {
            ContextCellState::Const => {
                let constant = slot_ref.tagged_value(self.broker());
                if !constant.has_value()
                    || (Ptr::to(&mut constant.arrow_object_ref()).arrow().is_string()
                        && !Ptr::to(&mut constant.arrow_object_ref()).arrow().is_internalized_string())
                {
                    return self.simplify_js_store_context(
                        node,
                        self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                        depth,
                    );
                }
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                access_builder.build_check_value(value, effect.p(), control, constant.deref_object_ref());
                self.replace_with_value(node, effect.to_node_ptr(), effect.to_node_ptr(), control.to_node_ptr());
                Reducer::changed(node)
            }
            ContextCellState::Smi => {
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                let smi_value = access_builder.build_check_smi(value, effect.p(), control, FeedbackSource::new());
                let smi_store = self.jsgraph().graph().new_node_node_effect(
                    self.jsgraph()
                        .simplified()
                        .store_field(Ptr::to(&mut AccessBuilder::for_context_cell_tagged_value()), true),
                    self.jsgraph().constant_no_hole_object_ref(slot_ref.base.base, self.broker()),
                    smi_value,
                    effect,
                    control,
                );
                self.replace_with_value(node, smi_store, smi_store, control.to_node_ptr());
                Reducer::changed(node)
            }
            ContextCellState::Int32 => {
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                let input_number =
                    access_builder.build_check_number_fits_int32(value, effect.p(), control, FeedbackSource::new());
                let double_store = self.jsgraph().graph().new_node_node_effect(
                    self.jsgraph()
                        .simplified()
                        .store_field(Ptr::to(&mut AccessBuilder::for_context_cell_int32_value()), true),
                    self.jsgraph.constant_no_hole_object_ref(slot_ref.base.base, self.broker()),
                    input_number,
                    effect,
                    control,
                );
                self.replace_with_value(node, double_store, double_store, control.to_node_ptr());
                Reducer::changed(node)
            }
            ContextCellState::Float64 => {
                self.broker().dependencies().depend_on_context_cell(slot_ref, state);
                let input_number = access_builder.build_check_number(value, effect.p(), control, FeedbackSource::new());
                let double_store = self.jsgraph().graph().new_node_node_effect(
                    self.jsgraph()
                        .simplified()
                        .store_field(Ptr::to(&mut AccessBuilder::for_context_cell_float64_value()), true),
                    self.jsgraph.constant_no_hole_object_ref(slot_ref.base.base, self.broker()),
                    input_number,
                    effect,
                    control,
                );
                self.replace_with_value(node, double_store, double_store, control.to_node_ptr());
                Reducer::changed(node)
            }
            ContextCellState::Detached => {
                let store = self.jsgraph().graph().new_node_node_effect(
                    self.jsgraph()
                        .simplified()
                        .store_field(Ptr::to(&mut AccessBuilder::for_context_slot(access.index())), true),
                    self.jsgraph().constant_no_hole_object_ref(concrete.base.base, self.broker()),
                    value,
                    effect,
                    control,
                );
                self.replace_with_value(node, store, store, control.to_node_ptr());
                Reducer::changed(node)
            }
        }
    }
}

pub unsafe fn get_module_context(
    broker: Ptr<JSHeapBroker>,
    node: Ptr<Node>,
    maybe_context: Maybe<OuterContext>,
) -> OptionalContextRef {
    let mut depth: usize = usize::MAX;
    let context = NodeProperties::get_outer_context(node, depth.p());
    let find_context = move |mut c: ContextRef| -> OptionalContextRef {
        while c.map(broker).instance_type() != instance_types::MODULE_CONTEXT_TYPE {
            let mut depth: usize = 1;
            c = c.previous(broker, depth.p());
            if depth != 0 {
                return OptionalContextRef::new();
            }
        }
        OptionalContextRef::from_ref_context_ref(c)
    };
    match context.opcode() {
        IrOpcodeValue::HeapConstant => {
            // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
            // the fact that the graph stores handles (and not refs). The assumption
            // is that any handle inserted into the graph is safe to read; but we
            // don't preserve the reason why it is safe to read. Thus we must
            // over-approximate here and assume the existence of a memory fence. In
            // the future, we should consider having the graph store ObjectRefs or
            // ObjectData pointer instead, which would make new ref construction here
            // unnecessary.
            let object = make_ref_assume_memory_fence_handle_heap_object(broker, heap_constant_of(context.op()));
            if object.is_context() {
                return find_context(object.as_context());
            }
        }
        IrOpcodeValue::Parameter => {
            let mut outer = OuterContext::new();
            if maybe_context.to_ptr(outer.p()) && is_context_parameter(context) {
                return find_context(make_ref_handle::<_, ContextRef>(broker, outer.context));
            }
        }
        _ => {}
    }
    OptionalContextRef::new()
}

impl JSContextSpecialization {
    pub unsafe fn reduce_js_get_import_meta(&self, node: Ptr<Node>) -> Reduction {
        let maybe_context = get_module_context(self.broker(), node, self.outer());
        if !maybe_context.has_value() {
            return Reducer::no_change();
        }
        let context = maybe_context.value();
        let module = context.get(self.broker(), ContextField::EXTENSION_INDEX as i32);
        if !module.has_value() {
            return Reducer::no_change();
        }
        let import_meta =
            Ptr::to(&mut module.arrow_object_ref()).arrow().as_source_text_module().import_meta(self.broker());
        if !import_meta.has_value() {
            return Reducer::no_change();
        }
        if Ptr::to(&mut import_meta.arrow_object_ref()).arrow().is_the_hole() {
            // The import.meta object has not yet been created. Let JSGenericLowering
            // replace the operator with a runtime call.
            return Reducer::no_change();
        }
        // DCHECK(import_meta->is_js_object());
        let import_meta_const =
            self.jsgraph().constant_no_hole_object_ref(import_meta.deref_object_ref(), self.broker());
        self.replace_with_value(node, import_meta_const, Ptr::null(), Ptr::null());
        Reducer::changed(import_meta_const)
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }
}
