// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::array::{array, array_0, array_0_2};
use crate::lib::functional::{NewCopy_2, New_3, __policy_func, __policy_storage, function, function_3, function_6, swap};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseFnFunction_21, OptionalStorageBaseFnFunction_21, optional, optional_2, optional_3,
};
use crate::lib::set::SetElementsKind;
use crate::lib::utility::__empty;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::container_utils::all_of_container;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT, SloppyTNode,
    TNode, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{AllocationType, ArgvMode, BranchHint, SYSTEM_POINTER_SIZE, StubCallMode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, ShiftKind, StoreRepresentation, TruncateKind};
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::simplified_operator::{
    ElementAccess, FieldAccess, GrowFastElementsMode, SimplifiedOperatorBuilder,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::functional::swap_fn;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_byte_size, elements_kind_to_shift_size, is_double_elements_kind,
    is_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSArrayBufferViewFlag, JSTypedArray};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::Number;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::SetOncePointer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::Destroy_3;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphAssemblerLabelType {
    Deferred,
    NonDeferred,
    Loop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper<const VAR_COUNT: usize> {
    pub _empty: u8,
}

impl GraphAssemblerHelper<0> {
    #[inline]
    pub unsafe fn init_node_array_0(reps: Ptr<array_0<MachineRepresentation, 1>>) -> array_0_2<Ptr<Node>> {
        array_0_2::<Ptr<Node>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData }
    }
}

impl<const VAR_COUNT: usize> GraphAssemblerHelper<VAR_COUNT> {
    #[inline]
    pub unsafe fn init_node_array(reps: Ptr<array<MachineRepresentation, VAR_COUNT>>) -> array<Ptr<Node>, VAR_COUNT> {
        array::<Ptr<Node>, VAR_COUNT> { __elems: [Ptr::null(); VAR_COUNT] }
    }
}

rt::forward!(GraphAssemblerHelper<0> as InitNodeArray<array_0<MachineRepresentation, 1>, array_0_2<Ptr<Node>>>: init_node_array(reps: Ptr<array_0<MachineRepresentation, 1>>) -> array_0_2<Ptr<Node>> = Self::init_node_array_0);

impl<const VAR_COUNT: usize> InitNodeArray<array<MachineRepresentation, VAR_COUNT>, array<Ptr<Node>, VAR_COUNT>>
    for GraphAssemblerHelper<VAR_COUNT>
{
    #[inline(always)]
    unsafe fn init_node_array(reps: Ptr<array<MachineRepresentation, VAR_COUNT>>) -> array<Ptr<Node>, VAR_COUNT> {
        GraphAssemblerHelper::<VAR_COUNT>::init_node_array(reps)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper4294967295 {
    pub _empty: u8,
}

impl GraphAssemblerHelper4294967295 {
    #[inline]
    pub unsafe fn init_node_array(
        ret: Ptr<SmallVector<Ptr<Node>, 4>>,
        reps: Ptr<SmallVector<MachineRepresentation, 4>>,
    ) {
        ret.construct_with_size::<{ INLINE_SIZE_4 }>(reps.size(), rt::zeroed!(allocator<Ptr<Node>>));
    }
}

/// Label with statically known count of incoming branches and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel<
    const VAR_COUNT: usize,
    T = array<Ptr<Node>, VAR_COUNT>,
    U = array<MachineRepresentation, VAR_COUNT>,
> {
    pub is_bound: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level: i32,
    pub merged_count: usize,
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
    pub bindings: T,
    pub representations: U,
}

pub type GraphAssemblerLabel0 = GraphAssemblerLabel<0, array_0_2<Ptr<Node>>, array_0<MachineRepresentation, 1>>;

pub type GraphAssemblerDynamicLabel =
    GraphAssemblerLabel<0xffffffff, SmallVector<Ptr<Node>, 4>, SmallVector<MachineRepresentation, 4>>;

impl GraphAssemblerLabel0 {
    #[inline]
    pub unsafe fn count(&self) -> usize { self.representations.size() }
}

impl<const VAR_COUNT: usize> GraphAssemblerLabel<VAR_COUNT> {
    #[inline]
    pub unsafe fn count(&self) -> usize { self.representations.size() }

    #[inline]
    pub unsafe fn phi_at_as<T: Copy>(&self, index: usize) -> TNode<T> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations[index]));
        TNode::unchecked_cast(self.phi_at(index))
    }

    // DCHECK(is_bound());
    // DCHECK_LT(index, Count());
    pub unsafe fn phi_at(&self, index: usize) -> Ptr<Node> { *self.bindings.index_mut(index) }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn count(&self) -> usize { self.representations.size() }

    #[inline]
    pub unsafe fn construct(
        &self,
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: Ptr<SmallVector<MachineRepresentation, 4>>,
    ) {
        self.m().is_bound = false;
        self.m().type_ = type_;
        self.m().loop_nesting_level = loop_nesting_level;
        self.m().merged_count = 0;
        GraphAssemblerHelper4294967295::init_node_array(self.bindings.p(), reps);
        self.representations.construct_move::<{ INLINE_SIZE_4 }, 4>(reps);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(is_bound() || merged_count == 0);
        self.representations.destroy();
        self.bindings.destroy();
    }

    // DCHECK(is_bound());
    // DCHECK_LT(index, Count());
    pub unsafe fn phi_at(&self, index: usize) -> Ptr<Node> { *self.bindings.index_mut(index) }
}

impl<const VAR_COUNT: usize, T: Copy, U: Copy> GraphAssemblerLabel<VAR_COUNT, T, U> {
    #[inline]
    pub unsafe fn is_used(&self) -> bool { self.merged_count > 0 }

    #[inline]
    pub unsafe fn new(type_: GraphAssemblerLabelType, loop_nesting_level: i32, reps: U) -> Self
    where
        GraphAssemblerHelper<VAR_COUNT>: InitNodeArray<U, T>,
    {
        Self {
            is_bound: false,
            type_,
            loop_nesting_level,
            merged_count: 0,
            effect: Ptr::null(),
            control: Ptr::null(),
            bindings: <GraphAssemblerHelper<VAR_COUNT> as InitNodeArray<U, T>>::init_node_array(reps.p()),
            representations: reps,
        }
    }

    #[inline]
    pub unsafe fn set_bound(&self) {
        // DCHECK(!is_bound());
        self.m().is_bound = true;
    }

    #[inline]
    pub unsafe fn is_deferred(&self) -> bool { matches!(self.type_, GraphAssemblerLabelType::Deferred) }

    #[inline]
    pub unsafe fn is_loop(&self) -> bool { matches!(self.type_, GraphAssemblerLabelType::Loop) }
}

impl rt::Destroy for GraphAssemblerDynamicLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerDynamicLabel) { GraphAssemblerDynamicLabel::destroy(&*this) }
}

pub trait InitNodeArray<T, U>: Sized {
    unsafe fn init_node_array(reps: Ptr<T>) -> U;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler {
    pub vptr: Ptr<rt::Table>,
    pub temp_zone: Ptr<Zone>,
    pub mcgraph: Ptr<MachineGraph>,
    pub default_branch_semantics: BranchSemantics,
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
    /// {node_changed_callback} should be called when a node outside the
    /// subgraph created by the graph assembler changes.
    pub node_changed_callback: optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>,
    /// Inline reducers enable reductions to be performed to nodes as they are
    /// added to the graph with the graph assembler.
    pub inline_reducers: ZoneVector<Ptr<Reducer>>,
    pub inline_reductions_blocked: bool,
    /// Track loop information in order to properly mark loop exits with
    /// {loop_exit,loop_exit_effect,loop_exit_value} nodes. The outermost level has
    /// a nesting level of 0. See also GraphAssembler::LoopScope.
    pub loop_nesting_level: i32,
    pub loop_headers: ZoneVector<Ptr<Ptr<Node>>>,
    /// Feature configuration. As more features are added, this should be turned
    /// into a bitfield.
    pub mark_loop_exits: bool,
}

/// Updates machinery for creating {loop_exit,loop_exit_effect,loop_exit_value}
/// nodes on loop exits (which are necessary for loop peeling).
///
/// All labels created while a LoopScope is live are considered to be inside
/// the loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLoopScope<T, const N: usize> {
    pub internal_scope: T,
    pub gasm: Ptr<GraphAssembler>,
    pub loop_header_label: GraphAssemblerLabel<N>,
}

/// The internal scope is only here to increment the graph assembler's
/// nesting level prior to `loop_header_label` creation below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopScopeInternalTagged {
    pub previous_loop_nesting_level: i32,
    pub gasm: Ptr<GraphAssembler>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopScopeInternal {
    pub previous_loop_nesting_level: i32,
    pub gasm: Ptr<GraphAssembler>,
}

impl LoopScopeInternalTagged {
    #[inline]
    pub unsafe fn new(gasm: Ptr<GraphAssembler>) -> Self {
        let this = Self { previous_loop_nesting_level: gasm.loop_nesting_level, gasm };
        gasm.m().loop_nesting_level = gasm.loop_nesting_level.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.gasm.m().loop_nesting_level = self.gasm.loop_nesting_level.wrapping_sub(1);
        // DCHECK_EQ(gasm->loop_nesting_level, previous_loop_nesting_level);
    }
}

impl LoopScopeInternal {
    #[inline]
    pub unsafe fn new(gasm: Ptr<GraphAssembler>) -> Self {
        let this = Self { previous_loop_nesting_level: gasm.loop_nesting_level, gasm };
        gasm.m().loop_nesting_level = gasm.loop_nesting_level.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.gasm.m().loop_nesting_level = self.gasm.loop_nesting_level.wrapping_sub(1);
        // DCHECK_EQ(gasm->loop_nesting_level, previous_loop_nesting_level);
    }
}

impl GraphAssemblerLoopScope<LoopScopeInternalTagged, 2> {
    #[inline]
    pub unsafe fn construct(&self, gasm: Ptr<GraphAssembler>) {
        self.m().internal_scope = LoopScopeInternalTagged::new(gasm);
        self.m().gasm = gasm;
        gasm.make_loop_label_with_2_reps(
            self.loop_header_label.p(),
            MachineRepresentation::Tagged,
            MachineRepresentation::Tagged,
        );
        // This feature may only be used if it has been enabled.
        // DCHECK(gasm->mark_loop_exits);
        gasm.loop_headers.push_back(Ptr::to(&mut self.loop_header_label.control.p()));
        // DCHECK_EQ(static_cast<int>(gasm->loop_headers.size()), gasm->loop_nesting_level);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(static_cast<int>(gasm->loop_headers.size()), gasm->loop_nesting_level);
        self.gasm.loop_headers.pop_back();
        self.internal_scope.destroy();
    }
}

impl GraphAssemblerLoopScope<LoopScopeInternal, 1> {
    #[inline]
    pub unsafe fn construct(&self, gasm: Ptr<GraphAssembler>) {
        self.m().internal_scope = LoopScopeInternal::new(gasm);
        self.m().gasm = gasm;
        gasm.make_loop_label_with_rep(self.loop_header_label.p(), MachineRepresentation::Tagged);
        // This feature may only be used if it has been enabled.
        // DCHECK(gasm->mark_loop_exits);
        gasm.loop_headers.push_back(Ptr::to(&mut self.loop_header_label.control.p()));
        // DCHECK_EQ(static_cast<int>(gasm->loop_headers.size()), gasm->loop_nesting_level);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(static_cast<int>(gasm->loop_headers.size()), gasm->loop_nesting_level);
        self.gasm.loop_headers.pop_back();
        self.internal_scope.destroy();
    }
}

impl<T: Copy, const N: usize> GraphAssemblerLoopScope<T, N> {
    #[inline]
    pub unsafe fn loop_header_label(&self) -> Ptr<GraphAssemblerLabel<N>> { self.loop_header_label.p() }
}

impl rt::Destroy for GraphAssemblerLoopScope<LoopScopeInternalTagged, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerLoopScope<LoopScopeInternalTagged, 2>) {
        GraphAssemblerLoopScope::<LoopScopeInternalTagged, 2>::destroy(&*this)
    }
}

impl rt::Destroy for GraphAssemblerLoopScope<LoopScopeInternal, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerLoopScope<LoopScopeInternal, 1>) {
        GraphAssemblerLoopScope::<LoopScopeInternal, 1>::destroy(&*this)
    }
}

/// Upon destruction, restores effect and control to the state at construction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestoreEffectControlScope {
    pub gasm: Ptr<GraphAssembler>,
    pub effect: Effect,
    pub control: Control,
}

impl RestoreEffectControlScope {
    #[inline]
    pub unsafe fn new(gasm: Ptr<GraphAssembler>) -> Self {
        Self { gasm, effect: gasm.effect(), control: gasm.control() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.gasm.m().effect = self.effect.to_node_ptr();
        self.gasm.m().control = self.control.to_node_ptr();
    }
}

impl rt::Destroy for RestoreEffectControlScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RestoreEffectControlScope) { RestoreEffectControlScope::destroy(&*this) }
}

impl GraphAssembler {
    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { unreachable!() }

    /// Create label.
    #[inline]
    pub unsafe fn make_label_for(&self, ret: Ptr<GraphAssemblerLabel0>, type_: GraphAssemblerLabelType) {
        let reps_array = array_0::<MachineRepresentation, 1> { __elems: [__empty { _empty: 0 }; 1], _of: PhantomData };
        *ret.m() = GraphAssemblerLabel0::new(type_, self.loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_with_3_reps(
        &self,
        ret: Ptr<GraphAssemblerLabel<3>>,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 3> { __elems: [reps, reps_2, reps_3] };
        *ret.m() = GraphAssemblerLabel::new(type_, self.loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_with_2_reps(
        &self,
        ret: Ptr<GraphAssemblerLabel<2>>,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 2> { __elems: [reps, reps_2] };
        *ret.m() = GraphAssemblerLabel::new(type_, self.loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_with_rep(
        &self,
        ret: Ptr<GraphAssemblerLabel<1>>,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 1> { __elems: [reps] };
        *ret.m() = GraphAssemblerLabel::new(type_, self.loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_with_reps(
        &self,
        ret: Ptr<GraphAssemblerDynamicLabel>,
        type_: GraphAssemblerLabelType,
        reps: Ptr<SmallVector<MachineRepresentation, 4>>,
    ) {
        let loop_nesting_level = self.loop_nesting_level;
        rt::object!(SmallVector<MachineRepresentation, 4>, t = <SmallVector<MachineRepresentation, 4>>::construct_move::<{ INLINE_SIZE_4 }, 4>(reps));
        ret.construct(type_, loop_nesting_level, t);
    }

    /// Convenience wrapper for creating non-deferred labels.
    #[inline]
    pub unsafe fn make_label(&self, ret: Ptr<GraphAssemblerLabel0>) {
        self.make_label_for(ret, GraphAssemblerLabelType::NonDeferred);
    }

    #[inline]
    pub unsafe fn make_label_machine_representation(
        &self,
        ret: Ptr<GraphAssemblerDynamicLabel>,
        reps: Ptr<SmallVector<MachineRepresentation, 4>>,
    ) {
        rt::object!(SmallVector<MachineRepresentation, 4>, t = <SmallVector<MachineRepresentation, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(reps));
        self.make_label_for_with_reps(ret, GraphAssemblerLabelType::NonDeferred, t);
    }

    #[inline]
    pub unsafe fn make_label_with_3_reps(
        &self,
        ret: Ptr<GraphAssemblerLabel<3>>,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        self.make_label_for_with_3_reps(ret, GraphAssemblerLabelType::NonDeferred, reps, reps_2, reps_3);
    }

    #[inline]
    pub unsafe fn make_label_with_2_reps(
        &self,
        ret: Ptr<GraphAssemblerLabel<2>>,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        self.make_label_for_with_2_reps(ret, GraphAssemblerLabelType::NonDeferred, reps, reps_2);
    }

    #[inline]
    pub unsafe fn make_label_with_rep(&self, ret: Ptr<GraphAssemblerLabel<1>>, reps: MachineRepresentation) {
        self.make_label_for_with_rep(ret, GraphAssemblerLabelType::NonDeferred, reps);
    }

    /// Convenience wrapper for creating loop labels.
    #[inline]
    pub unsafe fn make_loop_label_with_3_reps(
        &self,
        ret: Ptr<GraphAssemblerLabel<3>>,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        self.make_label_for_with_3_reps(ret, GraphAssemblerLabelType::Loop, reps, reps_2, reps_3);
    }

    #[inline]
    pub unsafe fn make_loop_label_with_2_reps(
        &self,
        ret: Ptr<GraphAssemblerLabel<2>>,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        self.make_label_for_with_2_reps(ret, GraphAssemblerLabelType::Loop, reps, reps_2);
    }

    #[inline]
    pub unsafe fn make_loop_label_with_rep(&self, ret: Ptr<GraphAssemblerLabel<1>>, reps: MachineRepresentation) {
        self.make_label_for_with_rep(ret, GraphAssemblerLabelType::Loop, reps);
    }

    /// Convenience wrapper for creating deferred labels.
    #[inline]
    pub unsafe fn make_deferred_label(&self, ret: Ptr<GraphAssemblerLabel0>) {
        self.make_label_for(ret, GraphAssemblerLabelType::Deferred);
    }

    #[inline]
    pub unsafe fn make_deferred_label_machine_representation(
        &self,
        ret: Ptr<GraphAssemblerLabel<1>>,
        reps: MachineRepresentation,
    ) {
        self.make_label_for_with_rep(ret, GraphAssemblerLabelType::Deferred, reps);
    }

    #[inline]
    pub unsafe fn type_guard<T: Copy>(&self, type_: Type, value: TNode<T>) -> TNode<T> {
        TNode::unchecked_cast(self.type_guard_node(type_, value.to_node_ptr()))
    }

    #[inline]
    pub unsafe fn add_node_as<T: Copy>(&self, node: Ptr<Node>) -> TNode<T> {
        TNode::unchecked_cast(self.add_node(node))
    }

    pub unsafe fn merge_state<T: Copy>(&self, label: Ptr<GraphAssemblerLabel<1>>, vars: TNode<T>) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(self.p()));
        let merged_count = label.merged_count as i32;
        let var_count = label.count();
        let var_array = array::<Ptr<Node>, 1> { __elems: [vars.to_node_ptr()] };
        let is_loop_exit = label.loop_nesting_level != self.loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // DCHECK(mark_loop_exits);
            // Jumping from loops to loops not supported.
            // DCHECK(!label->is_loop());
            // Currently only the simple case of jumping one level is supported.
            // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level - 1);
            // DCHECK(!loop_headers.empty());
            // DCHECK_NOT_NULL(*loop_headers.back());
            // Mark this exit to enable loop peeling.
            self.add_node(self.graph().new_node_node_operator_control(
                self.common().loop_exit(),
                self.control(),
                **self.loop_headers.back_mut(),
            ));
            self.add_node(self.graph().new_node_control_effect(
                self.common().loop_exit_effect(),
                self.effect(),
                self.control(),
            ));
            for i in 0..var_count {
                *var_array.index_mut(i).m() = self.add_node(self.graph().new_node_control_node(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *var_array.index_mut(i),
                    self.control(),
                ));
            }
        }
        if label.is_loop() {
            if merged_count == 0 {
                // DCHECK(!label->is_bound());
                label.m().control = self.graph().new_node_control_control(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.control(),
                    self.control(),
                );
                label.m().effect = self.graph().new_node_effect_effect(
                    self.common().effect_phi(2),
                    self.effect(),
                    self.effect(),
                    label.control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), label.effect, label.control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                for i in 0..var_count {
                    *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                        self.common().phi(*label.representations.index(i), 2),
                        *var_array.index_mut(i),
                        *var_array.index_mut(i),
                        label.control,
                    );
                }
            } else {
                // DCHECK(label->is_bound());
                // DCHECK_EQ(1, merged_count);
                label.control.replace_input(1, self.control().to_node_ptr());
                label.effect.replace_input(1, self.effect().to_node_ptr());
                for i in 0..var_count {
                    (*label.bindings.index_mut(i)).replace_input(1, *var_array.index_mut(i));
                    check!(!NodeProperties::is_typed(*var_array.index_mut(i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            label.m().control = self.control().to_node_ptr();
            label.m().effect = self.effect().to_node_ptr();
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = *var_array.index_mut(i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            label.m().control =
                self.graph().new_node_control_node(self.common().merge(2), label.control, self.control());
            label.m().effect = self.graph().new_node_effect_node_node(
                self.common().effect_phi(2),
                label.effect,
                self.effect(),
                label.control,
            );
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                    self.common().phi(*label.representations.index(i), 2),
                    *label.bindings.index_mut(i),
                    *var_array.index_mut(i),
                    label.control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            // DCHECK_EQ(IrOpcode::Merge, label->control->opcode());
            label.control.append_input(self.graph().zone(), self.control().to_node_ptr());
            NodeProperties::change_op(label.control, self.common().merge(merged_count.wrapping_add(1)));
            // DCHECK_EQ(IrOpcode::EffectPhi, label->effect->opcode());
            label.effect.replace_input(merged_count, self.effect().to_node_ptr());
            label.effect.append_input(self.graph().zone(), label.control);
            NodeProperties::change_op(label.effect, self.common().effect_phi(merged_count.wrapping_add(1)));
            for i in 0..var_count {
                // DCHECK_EQ(IrOpcode::Phi, label->bindings[i]->opcode());
                (*label.bindings.index_mut(i)).replace_input(merged_count, *var_array.index_mut(i));
                (*label.bindings.index_mut(i)).append_input(self.graph().zone(), label.control);
                NodeProperties::change_op(
                    *label.bindings.index_mut(i),
                    self.common().phi(*label.representations.index(i), merged_count.wrapping_add(1)),
                );
                if NodeProperties::is_typed(*label.bindings.index_mut(i)) {
                    check!(NodeProperties::is_typed(*var_array.index_mut(i)), c"NodeProperties::IsTyped(var_array[i])");
                    let old_type = NodeProperties::get_type(*label.bindings.index_mut(i));
                    let new_type =
                        Type::union_(old_type, NodeProperties::get_type(*var_array.index_mut(i)), self.graph().zone());
                    NodeProperties::set_type(*label.bindings.index_mut(i), new_type);
                }
            }
        }
        label.m().merged_count = label.merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_t_node<T: Copy, U: Copy>(
        &self,
        label: Ptr<GraphAssemblerLabel<2>>,
        vars: TNode<T>,
        vars_2: TNode<U>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(self.p()));
        let merged_count = label.merged_count as i32;
        let var_count = label.count();
        let var_array = array::<Ptr<Node>, 2> { __elems: [vars.to_node_ptr(), vars_2.to_node_ptr()] };
        let is_loop_exit = label.loop_nesting_level != self.loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // DCHECK(mark_loop_exits);
            // Jumping from loops to loops not supported.
            // DCHECK(!label->is_loop());
            // Currently only the simple case of jumping one level is supported.
            // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level - 1);
            // DCHECK(!loop_headers.empty());
            // DCHECK_NOT_NULL(*loop_headers.back());
            // Mark this exit to enable loop peeling.
            self.add_node(self.graph().new_node_node_operator_control(
                self.common().loop_exit(),
                self.control(),
                **self.loop_headers.back_mut(),
            ));
            self.add_node(self.graph().new_node_control_effect(
                self.common().loop_exit_effect(),
                self.effect(),
                self.control(),
            ));
            for i in 0..var_count {
                *var_array.index_mut(i).m() = self.add_node(self.graph().new_node_control_node(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *var_array.index_mut(i),
                    self.control(),
                ));
            }
        }
        if label.is_loop() {
            if merged_count == 0 {
                // DCHECK(!label->is_bound());
                label.m().control = self.graph().new_node_control_control(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.control(),
                    self.control(),
                );
                label.m().effect = self.graph().new_node_effect_effect(
                    self.common().effect_phi(2),
                    self.effect(),
                    self.effect(),
                    label.control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), label.effect, label.control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                for i in 0..var_count {
                    *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                        self.common().phi(*label.representations.index(i), 2),
                        *var_array.index_mut(i),
                        *var_array.index_mut(i),
                        label.control,
                    );
                }
            } else {
                // DCHECK(label->is_bound());
                // DCHECK_EQ(1, merged_count);
                label.control.replace_input(1, self.control().to_node_ptr());
                label.effect.replace_input(1, self.effect().to_node_ptr());
                for i in 0..var_count {
                    (*label.bindings.index_mut(i)).replace_input(1, *var_array.index_mut(i));
                    check!(!NodeProperties::is_typed(*var_array.index_mut(i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            label.m().control = self.control().to_node_ptr();
            label.m().effect = self.effect().to_node_ptr();
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = *var_array.index_mut(i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            label.m().control =
                self.graph().new_node_control_node(self.common().merge(2), label.control, self.control());
            label.m().effect = self.graph().new_node_effect_node_node(
                self.common().effect_phi(2),
                label.effect,
                self.effect(),
                label.control,
            );
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                    self.common().phi(*label.representations.index(i), 2),
                    *label.bindings.index_mut(i),
                    *var_array.index_mut(i),
                    label.control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            // DCHECK_EQ(IrOpcode::Merge, label->control->opcode());
            label.control.append_input(self.graph().zone(), self.control().to_node_ptr());
            NodeProperties::change_op(label.control, self.common().merge(merged_count.wrapping_add(1)));
            // DCHECK_EQ(IrOpcode::EffectPhi, label->effect->opcode());
            label.effect.replace_input(merged_count, self.effect().to_node_ptr());
            label.effect.append_input(self.graph().zone(), label.control);
            NodeProperties::change_op(label.effect, self.common().effect_phi(merged_count.wrapping_add(1)));
            for i in 0..var_count {
                // DCHECK_EQ(IrOpcode::Phi, label->bindings[i]->opcode());
                (*label.bindings.index_mut(i)).replace_input(merged_count, *var_array.index_mut(i));
                (*label.bindings.index_mut(i)).append_input(self.graph().zone(), label.control);
                NodeProperties::change_op(
                    *label.bindings.index_mut(i),
                    self.common().phi(*label.representations.index(i), merged_count.wrapping_add(1)),
                );
                if NodeProperties::is_typed(*label.bindings.index_mut(i)) {
                    check!(NodeProperties::is_typed(*var_array.index_mut(i)), c"NodeProperties::IsTyped(var_array[i])");
                    let old_type = NodeProperties::get_type(*label.bindings.index_mut(i));
                    let new_type =
                        Type::union_(old_type, NodeProperties::get_type(*var_array.index_mut(i)), self.graph().zone());
                    NodeProperties::set_type(*label.bindings.index_mut(i), new_type);
                }
            }
        }
        label.m().merged_count = label.merged_count.wrapping_add(1);
    }

    /// Basic control operations.
    pub unsafe fn bind<const VAR_COUNT: usize>(&self, label: Ptr<GraphAssemblerLabel<VAR_COUNT>>) {
        // DCHECK_NULL(control());
        // DCHECK_NULL(effect());
        // DCHECK_LT(0, label->merged_count);
        // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level);
        self.m().control = label.control;
        self.m().effect = label.effect;
        label.set_bound();
        if label.merged_count > 1 || label.is_loop() {
            self.add_node(label.control);
            self.add_node(label.effect);
            let mut i: usize = 0;
            while i < label.count() {
                self.add_node(*label.bindings.index_mut(i));
                i += 1;
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            self.m().control =
                self.add_node(self.graph().new_node_operator_control(self.common().merge(1), self.control()));
        }
    }

    pub unsafe fn branch_with_hint<T: Copy>(
        &self,
        condition: Ptr<Node>,
        if_true: Ptr<GraphAssemblerLabel<1>>,
        if_false: Ptr<GraphAssemblerLabel<1>>,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        self.branch_impl(self.default_branch_semantics, condition, if_true, if_false, hint, vars);
    }

    pub unsafe fn branch_impl<T: Copy>(
        &self,
        semantics: BranchSemantics,
        condition: Ptr<Node>,
        if_true: Ptr<GraphAssemblerLabel<1>>,
        if_false: Ptr<GraphAssemblerLabel<1>>,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        // DCHECK_NOT_NULL(control());
        let branch =
            self.graph().new_node_control_node(self.common().branch(hint, semantics), condition, self.control());
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        self.merge_state(if_true, vars);
        self.m().control = self.graph().new_node_with_node(self.common().if_false(), branch);
        self.merge_state(if_false, vars);
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }

    pub unsafe fn goto<Vars0: Copy>(&self, label: Ptr<GraphAssemblerLabel<1>>, vars: Vars0)
    where
        Self: MergeState<Vars0>,
    {
        // DCHECK_NOT_NULL(control());
        // DCHECK_NOT_NULL(effect());
        <Self as MergeState<Vars0>>::merge_state(self, label, vars);
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }

    pub unsafe fn goto_t_node<T: Copy, U: Copy>(
        &self,
        label: Ptr<GraphAssemblerLabel<2>>,
        vars: TNode<T>,
        vars_2: TNode<U>,
    ) {
        // DCHECK_NOT_NULL(control());
        // DCHECK_NOT_NULL(effect());
        self.merge_state_t_node(label, vars, vars_2);
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }

    // Control helpers.

    /// {GotoIf(c, l, h)} is equivalent to {branch_with_hint(c, l, templ, h);
    /// Bind(templ)}.
    pub unsafe fn goto_if_with_hint<Vars0: Copy>(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel<1>>,
        hint: BranchHint,
        vars: Vars0,
    ) where
        Self: MergeState<Vars0>,
    {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        <Self as MergeState<Vars0>>::merge_state(self, label, vars);
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_false(), branch));
    }

    /// {GotoIfNot(c, l, h)} is equivalent to {branch_with_hint(c, templ, l, h);
    /// Bind(templ)}.
    /// The branch hint refers to the expected outcome of the provided condition,
    /// so {GotoIfNot(..., BranchHint::kTrue)} means "optimize for the case where
    /// the branch is *not* taken".
    pub unsafe fn goto_if_not_with_hint<Vars0: Copy>(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel<1>>,
        hint: BranchHint,
        vars: Vars0,
    ) where
        Self: MergeState<Vars0>,
    {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_false(), branch);
        <Self as MergeState<Vars0>>::merge_state(self, label, vars);
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_true(), branch));
    }

    /// {GotoIf(c, l)} is equivalent to {Branch(c, l, templ);Bind(templ)}.
    pub unsafe fn goto_if<Vars0: Copy>(&self, condition: Ptr<Node>, label: Ptr<GraphAssemblerLabel<1>>, vars: Vars0)
    where
        Self: MergeState<Vars0>,
    {
        let hint: BranchHint = if label.is_deferred() { BranchHint::False } else { BranchHint::None };
        self.goto_if_with_hint(condition, label, hint, vars);
    }

    /// {GotoIfNot(c, l)} is equivalent to {Branch(c, templ, l);Bind(templ)}.
    pub unsafe fn goto_if_not<Vars0: Copy>(&self, condition: Ptr<Node>, label: Ptr<GraphAssemblerLabel<1>>, vars: Vars0)
    where
        Self: MergeState<Vars0>,
    {
        let hint: BranchHint = if label.is_deferred() { BranchHint::True } else { BranchHint::None };
        self.goto_if_not_with_hint(condition, label, hint, vars);
    }

    #[inline]
    pub unsafe fn has_active_block(&self) -> bool {
        // This is false if the current block has been terminated (e.g. by a Goto or
        // Unreachable). In that case, a new label must be bound before we can
        // continue emitting nodes.
        !self.control().to_node_ptr().is_null()
    }

    /// Updates current effect and control based on outputs of {node}.
    #[inline(always)]
    pub unsafe fn update_effect_control_with(&self, node: Ptr<Node>) {
        if node.op().effect_output_count() > 0 {
            self.m().effect = node;
        }
        if node.op().control_output_count() > 0 {
            self.m().control = node;
        }
    }

    #[inline]
    pub unsafe fn control(&self) -> Control { Control::new(self.control) }

    #[inline]
    pub unsafe fn effect(&self) -> Effect { Effect::new(self.effect) }

    #[inline]
    pub unsafe fn mcgraph(&self) -> Ptr<MachineGraph> { self.mcgraph }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.mcgraph.graph() }

    #[inline]
    pub unsafe fn temp_zone(&self) -> Ptr<Zone> { self.temp_zone }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.mcgraph().common() }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.mcgraph().machine() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerVtable {
    pub destroy: unsafe fn(*mut GraphAssembler),
    pub delete: unsafe fn(*mut GraphAssembler),
    pub simplified: unsafe fn(*mut GraphAssembler) -> *mut SimplifiedOperatorBuilder,
}

pub static GRAPH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<GraphAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        simplified: |p0| unsafe {
            let p_ = (*p0).simplified();
            p_.raw()
        },
    },
},));

impl GraphAssembler {
    pub unsafe fn merge_state_2(&self, label: Ptr<GraphAssemblerLabel0>) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(self.p()));
        let merged_count = label.merged_count as i32;
        let var_count = label.count();
        let var_array = array_0_2::<Ptr<Node>> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData };
        let is_loop_exit = label.loop_nesting_level != self.loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // DCHECK(mark_loop_exits);
            // Jumping from loops to loops not supported.
            // DCHECK(!label->is_loop());
            // Currently only the simple case of jumping one level is supported.
            // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level - 1);
            // DCHECK(!loop_headers.empty());
            // DCHECK_NOT_NULL(*loop_headers.back());
            // Mark this exit to enable loop peeling.
            self.add_node(self.graph().new_node_node_operator_control(
                self.common().loop_exit(),
                self.control(),
                **self.loop_headers.back_mut(),
            ));
            self.add_node(self.graph().new_node_control_effect(
                self.common().loop_exit_effect(),
                self.effect(),
                self.control(),
            ));
            for i in 0..var_count {
                *var_array.index(i).m() = self.add_node(self.graph().new_node_control_node(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *var_array.index(i),
                    self.control(),
                ));
            }
        }
        if label.is_loop() {
            if merged_count == 0 {
                // DCHECK(!label->is_bound());
                label.m().control = self.graph().new_node_control_control(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.control(),
                    self.control(),
                );
                label.m().effect = self.graph().new_node_effect_effect(
                    self.common().effect_phi(2),
                    self.effect(),
                    self.effect(),
                    label.control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), label.effect, label.control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                for i in 0..var_count {
                    *label.bindings.index(i).m() = self.graph().new_node_with_3_nodes(
                        self.common().phi(*label.representations.index(i), 2),
                        *var_array.index(i),
                        *var_array.index(i),
                        label.control,
                    );
                }
            } else {
                // DCHECK(label->is_bound());
                // DCHECK_EQ(1, merged_count);
                label.control.replace_input(1, self.control().to_node_ptr());
                label.effect.replace_input(1, self.effect().to_node_ptr());
                for i in 0..var_count {
                    (*label.bindings.index(i)).replace_input(1, *var_array.index(i));
                    check!(!NodeProperties::is_typed(*var_array.index(i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            label.m().control = self.control().to_node_ptr();
            label.m().effect = self.effect().to_node_ptr();
            for i in 0..var_count {
                *label.bindings.index(i).m() = *var_array.index(i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            label.m().control =
                self.graph().new_node_control_node(self.common().merge(2), label.control, self.control());
            label.m().effect = self.graph().new_node_effect_node_node(
                self.common().effect_phi(2),
                label.effect,
                self.effect(),
                label.control,
            );
            for i in 0..var_count {
                *label.bindings.index(i).m() = self.graph().new_node_with_3_nodes(
                    self.common().phi(*label.representations.index(i), 2),
                    *label.bindings.index(i),
                    *var_array.index(i),
                    label.control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            // DCHECK_EQ(IrOpcode::Merge, label->control->opcode());
            label.control.append_input(self.graph().zone(), self.control().to_node_ptr());
            NodeProperties::change_op(label.control, self.common().merge(merged_count.wrapping_add(1)));
            // DCHECK_EQ(IrOpcode::EffectPhi, label->effect->opcode());
            label.effect.replace_input(merged_count, self.effect().to_node_ptr());
            label.effect.append_input(self.graph().zone(), label.control);
            NodeProperties::change_op(label.effect, self.common().effect_phi(merged_count.wrapping_add(1)));
            for i in 0..var_count {
                // DCHECK_EQ(IrOpcode::Phi, label->bindings[i]->opcode());
                (*label.bindings.index(i)).replace_input(merged_count, *var_array.index(i));
                (*label.bindings.index(i)).append_input(self.graph().zone(), label.control);
                NodeProperties::change_op(
                    *label.bindings.index(i),
                    self.common().phi(*label.representations.index(i), merged_count.wrapping_add(1)),
                );
                if NodeProperties::is_typed(*label.bindings.index(i)) {
                    check!(NodeProperties::is_typed(*var_array.index(i)), c"NodeProperties::IsTyped(var_array[i])");
                    let old_type = NodeProperties::get_type(*label.bindings.index(i));
                    let new_type =
                        Type::union_(old_type, NodeProperties::get_type(*var_array.index(i)), self.graph().zone());
                    NodeProperties::set_type(*label.bindings.index(i), new_type);
                }
            }
        }
        label.m().merged_count = label.merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_graph_assembler_dynamic_label(
        &self,
        label: Ptr<GraphAssemblerDynamicLabel>,
        vars: Ptr<SmallVector<Ptr<Node>, 4>>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(self.p()));
        let merged_count = label.merged_count as i32;
        let var_count = label.count();
        rt::object!(
            SmallVector<Ptr<Node>, 4>,
            var_array = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(vars)
        );
        let is_loop_exit = label.loop_nesting_level != self.loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // DCHECK(mark_loop_exits);
            // Jumping from loops to loops not supported.
            // DCHECK(!label->is_loop());
            // Currently only the simple case of jumping one level is supported.
            // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level - 1);
            // DCHECK(!loop_headers.empty());
            // DCHECK_NOT_NULL(*loop_headers.back());
            // Mark this exit to enable loop peeling.
            self.add_node(self.graph().new_node_node_operator_control(
                self.common().loop_exit(),
                self.control(),
                **self.loop_headers.back_mut(),
            ));
            self.add_node(self.graph().new_node_control_effect(
                self.common().loop_exit_effect(),
                self.effect(),
                self.control(),
            ));
            for i in 0..var_count {
                *var_array.index_mut(i).m() = self.add_node(self.graph().new_node_control_node(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *var_array.index_mut(i),
                    self.control(),
                ));
            }
        }
        if label.is_loop() {
            if merged_count == 0 {
                // DCHECK(!label->is_bound());
                label.m().control = self.graph().new_node_control_control(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.control(),
                    self.control(),
                );
                label.m().effect = self.graph().new_node_effect_effect(
                    self.common().effect_phi(2),
                    self.effect(),
                    self.effect(),
                    label.control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), label.effect, label.control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                for i in 0..var_count {
                    *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                        self.common().phi(*label.representations.index(i), 2),
                        *var_array.index_mut(i),
                        *var_array.index_mut(i),
                        label.control,
                    );
                }
            } else {
                // DCHECK(label->is_bound());
                // DCHECK_EQ(1, merged_count);
                label.control.replace_input(1, self.control().to_node_ptr());
                label.effect.replace_input(1, self.effect().to_node_ptr());
                for i in 0..var_count {
                    (*label.bindings.index_mut(i)).replace_input(1, *var_array.index_mut(i));
                    check!(!NodeProperties::is_typed(*var_array.index_mut(i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            label.m().control = self.control().to_node_ptr();
            label.m().effect = self.effect().to_node_ptr();
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = *var_array.index_mut(i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            label.m().control =
                self.graph().new_node_control_node(self.common().merge(2), label.control, self.control());
            label.m().effect = self.graph().new_node_effect_node_node(
                self.common().effect_phi(2),
                label.effect,
                self.effect(),
                label.control,
            );
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                    self.common().phi(*label.representations.index(i), 2),
                    *label.bindings.index_mut(i),
                    *var_array.index_mut(i),
                    label.control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            // DCHECK_EQ(IrOpcode::Merge, label->control->opcode());
            label.control.append_input(self.graph().zone(), self.control().to_node_ptr());
            NodeProperties::change_op(label.control, self.common().merge(merged_count.wrapping_add(1)));
            // DCHECK_EQ(IrOpcode::EffectPhi, label->effect->opcode());
            label.effect.replace_input(merged_count, self.effect().to_node_ptr());
            label.effect.append_input(self.graph().zone(), label.control);
            NodeProperties::change_op(label.effect, self.common().effect_phi(merged_count.wrapping_add(1)));
            for i in 0..var_count {
                // DCHECK_EQ(IrOpcode::Phi, label->bindings[i]->opcode());
                (*label.bindings.index_mut(i)).replace_input(merged_count, *var_array.index_mut(i));
                (*label.bindings.index_mut(i)).append_input(self.graph().zone(), label.control);
                NodeProperties::change_op(
                    *label.bindings.index_mut(i),
                    self.common().phi(*label.representations.index(i), merged_count.wrapping_add(1)),
                );
                if NodeProperties::is_typed(*label.bindings.index_mut(i)) {
                    check!(NodeProperties::is_typed(*var_array.index_mut(i)), c"NodeProperties::IsTyped(var_array[i])");
                    let old_type = NodeProperties::get_type(*label.bindings.index_mut(i));
                    let new_type =
                        Type::union_(old_type, NodeProperties::get_type(*var_array.index_mut(i)), self.graph().zone());
                    NodeProperties::set_type(*label.bindings.index_mut(i), new_type);
                }
            }
        }
        label.m().merged_count = label.merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node(
        &self,
        label: Ptr<GraphAssemblerLabel<3>>,
        vars: Ptr<Node>,
        vars_2: Ptr<Node>,
        vars_3: Ptr<Node>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(self.p()));
        let merged_count = label.merged_count as i32;
        let var_count = label.count();
        let var_array = array::<Ptr<Node>, 3> { __elems: [vars, vars_2, vars_3] };
        let is_loop_exit = label.loop_nesting_level != self.loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // DCHECK(mark_loop_exits);
            // Jumping from loops to loops not supported.
            // DCHECK(!label->is_loop());
            // Currently only the simple case of jumping one level is supported.
            // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level - 1);
            // DCHECK(!loop_headers.empty());
            // DCHECK_NOT_NULL(*loop_headers.back());
            // Mark this exit to enable loop peeling.
            self.add_node(self.graph().new_node_node_operator_control(
                self.common().loop_exit(),
                self.control(),
                **self.loop_headers.back_mut(),
            ));
            self.add_node(self.graph().new_node_control_effect(
                self.common().loop_exit_effect(),
                self.effect(),
                self.control(),
            ));
            for i in 0..var_count {
                *var_array.index_mut(i).m() = self.add_node(self.graph().new_node_control_node(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *var_array.index_mut(i),
                    self.control(),
                ));
            }
        }
        if label.is_loop() {
            if merged_count == 0 {
                // DCHECK(!label->is_bound());
                label.m().control = self.graph().new_node_control_control(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.control(),
                    self.control(),
                );
                label.m().effect = self.graph().new_node_effect_effect(
                    self.common().effect_phi(2),
                    self.effect(),
                    self.effect(),
                    label.control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), label.effect, label.control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                for i in 0..var_count {
                    *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                        self.common().phi(*label.representations.index(i), 2),
                        *var_array.index_mut(i),
                        *var_array.index_mut(i),
                        label.control,
                    );
                }
            } else {
                // DCHECK(label->is_bound());
                // DCHECK_EQ(1, merged_count);
                label.control.replace_input(1, self.control().to_node_ptr());
                label.effect.replace_input(1, self.effect().to_node_ptr());
                for i in 0..var_count {
                    (*label.bindings.index_mut(i)).replace_input(1, *var_array.index_mut(i));
                    check!(!NodeProperties::is_typed(*var_array.index_mut(i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            label.m().control = self.control().to_node_ptr();
            label.m().effect = self.effect().to_node_ptr();
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = *var_array.index_mut(i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            label.m().control =
                self.graph().new_node_control_node(self.common().merge(2), label.control, self.control());
            label.m().effect = self.graph().new_node_effect_node_node(
                self.common().effect_phi(2),
                label.effect,
                self.effect(),
                label.control,
            );
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                    self.common().phi(*label.representations.index(i), 2),
                    *label.bindings.index_mut(i),
                    *var_array.index_mut(i),
                    label.control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            // DCHECK_EQ(IrOpcode::Merge, label->control->opcode());
            label.control.append_input(self.graph().zone(), self.control().to_node_ptr());
            NodeProperties::change_op(label.control, self.common().merge(merged_count.wrapping_add(1)));
            // DCHECK_EQ(IrOpcode::EffectPhi, label->effect->opcode());
            label.effect.replace_input(merged_count, self.effect().to_node_ptr());
            label.effect.append_input(self.graph().zone(), label.control);
            NodeProperties::change_op(label.effect, self.common().effect_phi(merged_count.wrapping_add(1)));
            for i in 0..var_count {
                // DCHECK_EQ(IrOpcode::Phi, label->bindings[i]->opcode());
                (*label.bindings.index_mut(i)).replace_input(merged_count, *var_array.index_mut(i));
                (*label.bindings.index_mut(i)).append_input(self.graph().zone(), label.control);
                NodeProperties::change_op(
                    *label.bindings.index_mut(i),
                    self.common().phi(*label.representations.index(i), merged_count.wrapping_add(1)),
                );
                if NodeProperties::is_typed(*label.bindings.index_mut(i)) {
                    check!(NodeProperties::is_typed(*var_array.index_mut(i)), c"NodeProperties::IsTyped(var_array[i])");
                    let old_type = NodeProperties::get_type(*label.bindings.index_mut(i));
                    let new_type =
                        Type::union_(old_type, NodeProperties::get_type(*var_array.index_mut(i)), self.graph().zone());
                    NodeProperties::set_type(*label.bindings.index_mut(i), new_type);
                }
            }
        }
        label.m().merged_count = label.merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_graph_assembler_label(&self, label: Ptr<GraphAssemblerLabel<1>>, vars: Ptr<Node>) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(self.p()));
        let merged_count = label.merged_count as i32;
        let var_count = label.count();
        let var_array = array::<Ptr<Node>, 1> { __elems: [vars] };
        let is_loop_exit = label.loop_nesting_level != self.loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // DCHECK(mark_loop_exits);
            // Jumping from loops to loops not supported.
            // DCHECK(!label->is_loop());
            // Currently only the simple case of jumping one level is supported.
            // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level - 1);
            // DCHECK(!loop_headers.empty());
            // DCHECK_NOT_NULL(*loop_headers.back());
            // Mark this exit to enable loop peeling.
            self.add_node(self.graph().new_node_node_operator_control(
                self.common().loop_exit(),
                self.control(),
                **self.loop_headers.back_mut(),
            ));
            self.add_node(self.graph().new_node_control_effect(
                self.common().loop_exit_effect(),
                self.effect(),
                self.control(),
            ));
            for i in 0..var_count {
                *var_array.index_mut(i).m() = self.add_node(self.graph().new_node_control_node(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *var_array.index_mut(i),
                    self.control(),
                ));
            }
        }
        if label.is_loop() {
            if merged_count == 0 {
                // DCHECK(!label->is_bound());
                label.m().control = self.graph().new_node_control_control(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.control(),
                    self.control(),
                );
                label.m().effect = self.graph().new_node_effect_effect(
                    self.common().effect_phi(2),
                    self.effect(),
                    self.effect(),
                    label.control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), label.effect, label.control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                for i in 0..var_count {
                    *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                        self.common().phi(*label.representations.index(i), 2),
                        *var_array.index_mut(i),
                        *var_array.index_mut(i),
                        label.control,
                    );
                }
            } else {
                // DCHECK(label->is_bound());
                // DCHECK_EQ(1, merged_count);
                label.control.replace_input(1, self.control().to_node_ptr());
                label.effect.replace_input(1, self.effect().to_node_ptr());
                for i in 0..var_count {
                    (*label.bindings.index_mut(i)).replace_input(1, *var_array.index_mut(i));
                    check!(!NodeProperties::is_typed(*var_array.index_mut(i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            label.m().control = self.control().to_node_ptr();
            label.m().effect = self.effect().to_node_ptr();
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = *var_array.index_mut(i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            label.m().control =
                self.graph().new_node_control_node(self.common().merge(2), label.control, self.control());
            label.m().effect = self.graph().new_node_effect_node_node(
                self.common().effect_phi(2),
                label.effect,
                self.effect(),
                label.control,
            );
            for i in 0..var_count {
                *label.bindings.index_mut(i).m() = self.graph().new_node_with_3_nodes(
                    self.common().phi(*label.representations.index(i), 2),
                    *label.bindings.index_mut(i),
                    *var_array.index_mut(i),
                    label.control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            // DCHECK_EQ(IrOpcode::Merge, label->control->opcode());
            label.control.append_input(self.graph().zone(), self.control().to_node_ptr());
            NodeProperties::change_op(label.control, self.common().merge(merged_count.wrapping_add(1)));
            // DCHECK_EQ(IrOpcode::EffectPhi, label->effect->opcode());
            label.effect.replace_input(merged_count, self.effect().to_node_ptr());
            label.effect.append_input(self.graph().zone(), label.control);
            NodeProperties::change_op(label.effect, self.common().effect_phi(merged_count.wrapping_add(1)));
            for i in 0..var_count {
                // DCHECK_EQ(IrOpcode::Phi, label->bindings[i]->opcode());
                (*label.bindings.index_mut(i)).replace_input(merged_count, *var_array.index_mut(i));
                (*label.bindings.index_mut(i)).append_input(self.graph().zone(), label.control);
                NodeProperties::change_op(
                    *label.bindings.index_mut(i),
                    self.common().phi(*label.representations.index(i), merged_count.wrapping_add(1)),
                );
                if NodeProperties::is_typed(*label.bindings.index_mut(i)) {
                    check!(NodeProperties::is_typed(*var_array.index_mut(i)), c"NodeProperties::IsTyped(var_array[i])");
                    let old_type = NodeProperties::get_type(*label.bindings.index_mut(i));
                    let new_type =
                        Type::union_(old_type, NodeProperties::get_type(*var_array.index_mut(i)), self.graph().zone());
                    NodeProperties::set_type(*label.bindings.index_mut(i), new_type);
                }
            }
        }
        label.m().merged_count = label.merged_count.wrapping_add(1);
    }
}

impl<T: Copy> MergeState<TNode<T>> for GraphAssembler {
    #[inline(always)]
    unsafe fn merge_state(&self, label: Ptr<GraphAssemblerLabel<1>>, vars: TNode<T>) {
        GraphAssembler::merge_state::<T>(self, label, vars)
    }
}

rt::forward!(GraphAssembler as MergeState<Ptr<Node>>: merge_state(&self, label: Ptr<GraphAssemblerLabel<1>>, vars: Ptr<Node>) = Self::merge_state_graph_assembler_label);

impl GraphAssembler {
    pub unsafe fn bind_0(&self, label: Ptr<GraphAssemblerLabel0>) {
        // DCHECK_NULL(control());
        // DCHECK_NULL(effect());
        // DCHECK_LT(0, label->merged_count);
        // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level);
        self.m().control = label.control;
        self.m().effect = label.effect;
        label.set_bound();
        if label.merged_count > 1 || label.is_loop() {
            self.add_node(label.control);
            self.add_node(label.effect);
            let mut i: usize = 0;
            while i < label.count() {
                self.add_node(*label.bindings.index(i));
                i += 1;
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            self.m().control =
                self.add_node(self.graph().new_node_operator_control(self.common().merge(1), self.control()));
        }
    }

    pub unsafe fn bind_4294967295(&self, label: Ptr<GraphAssemblerDynamicLabel>) {
        // DCHECK_NULL(control());
        // DCHECK_NULL(effect());
        // DCHECK_LT(0, label->merged_count);
        // DCHECK_EQ(label->loop_nesting_level, loop_nesting_level);
        self.m().control = label.control;
        self.m().effect = label.effect;
        label.set_bound();
        if label.merged_count > 1 || label.is_loop() {
            self.add_node(label.control);
            self.add_node(label.effect);
            let mut i: usize = 0;
            while i < label.count() {
                self.add_node(*label.bindings.index_mut(i));
                i += 1;
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            self.m().control =
                self.add_node(self.graph().new_node_operator_control(self.common().merge(1), self.control()));
        }
    }

    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn branch(
        &self,
        condition: Ptr<Node>,
        if_true: Ptr<GraphAssemblerLabel0>,
        if_false: Ptr<GraphAssemblerLabel0>,
    ) {
        let mut hint = BranchHint::None;
        if if_true.is_deferred() != if_false.is_deferred() {
            hint = if if_false.is_deferred() { BranchHint::True } else { BranchHint::False };
        }
        self.branch_impl_branch_semantics(self.default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn branch_with_hint_node(
        &self,
        condition: Ptr<Node>,
        if_true: Ptr<GraphAssemblerLabel0>,
        if_false: Ptr<GraphAssemblerLabel0>,
        hint: BranchHint,
    ) {
        self.branch_impl_branch_semantics(self.default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn machine_branch(
        &self,
        condition: TNode<Word32T>,
        if_true: Ptr<GraphAssemblerLabel0>,
        if_false: Ptr<GraphAssemblerLabel0>,
        hint: BranchHint,
    ) {
        self.branch_impl_branch_semantics(BranchSemantics::Machine, condition.to_node_ptr(), if_true, if_false, hint);
    }

    pub unsafe fn branch_impl_branch_semantics(
        &self,
        semantics: BranchSemantics,
        condition: Ptr<Node>,
        if_true: Ptr<GraphAssemblerLabel0>,
        if_false: Ptr<GraphAssemblerLabel0>,
        hint: BranchHint,
    ) {
        // DCHECK_NOT_NULL(control());
        let branch =
            self.graph().new_node_control_node(self.common().branch(hint, semantics), condition, self.control());
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        self.merge_state_2(if_true);
        self.m().control = self.graph().new_node_with_node(self.common().if_false(), branch);
        self.merge_state_2(if_false);
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }
}

pub trait MergeState<Vars0>: Sized {
    unsafe fn merge_state(&self, label: Ptr<GraphAssemblerLabel<1>>, vars: Vars0);
}

impl GraphAssembler {
    pub unsafe fn goto_graph_assembler_label(&self, label: Ptr<GraphAssemblerLabel0>) {
        // DCHECK_NOT_NULL(control());
        // DCHECK_NOT_NULL(effect());
        self.merge_state_2(label);
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }

    pub unsafe fn goto_node_small_vector(
        &self,
        label: Ptr<GraphAssemblerDynamicLabel>,
        vars: Ptr<SmallVector<Ptr<Node>, 4>>,
    ) {
        // DCHECK_NOT_NULL(control());
        // DCHECK_NOT_NULL(effect());
        {
            rt::object!(
                SmallVector<Ptr<Node>, 4>,
                t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(vars)
            );
            self.merge_state_graph_assembler_dynamic_label(label, t);
        }
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }

    pub unsafe fn goto_node(
        &self,
        label: Ptr<GraphAssemblerLabel<3>>,
        vars: Ptr<Node>,
        vars_2: Ptr<Node>,
        vars_3: Ptr<Node>,
    ) {
        // DCHECK_NOT_NULL(control());
        // DCHECK_NOT_NULL(effect());
        self.merge_state_node(label, vars, vars_2, vars_3);
        self.m().control = Ptr::null();
        self.m().effect = Ptr::null();
    }

    pub unsafe fn goto_if_with_hint_2(&self, condition: Ptr<Node>, label: Ptr<GraphAssemblerLabel0>, hint: BranchHint) {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        self.merge_state_2(label);
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_false(), branch));
    }

    pub unsafe fn goto_if_with_hint_node(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerDynamicLabel>,
        hint: BranchHint,
        vars: Ptr<SmallVector<Ptr<Node>, 4>>,
    ) {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        {
            rt::object!(
                SmallVector<Ptr<Node>, 4>,
                t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(vars)
            );
            self.merge_state_graph_assembler_dynamic_label(label, t);
        }
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_false(), branch));
    }

    pub unsafe fn goto_if_with_hint_branch_hint(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel<2>>,
        hint: BranchHint,
        vars: TNode<Object>,
        vars_2: TNode<Boolean>,
    ) {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        self.merge_state_t_node(label, vars, vars_2);
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_false(), branch));
    }

    pub unsafe fn goto_if_with_hint_graph_assembler_label(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel<3>>,
        hint: BranchHint,
        vars: Ptr<Node>,
        vars_2: Ptr<Node>,
        vars_3: Ptr<Node>,
    ) {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_true(), branch);
        self.merge_state_node(label, vars, vars_2, vars_3);
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_false(), branch));
    }

    pub unsafe fn goto_if_not_with_hint_node(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel0>,
        hint: BranchHint,
    ) {
        let branch = self.graph().new_node_control_node(
            self.common().branch(hint, self.default_branch_semantics),
            condition,
            self.control(),
        );
        self.m().control = self.graph().new_node_with_node(self.common().if_false(), branch);
        self.merge_state_2(label);
        self.m().control = self.add_node(self.graph().new_node_with_node(self.common().if_true(), branch));
    }

    pub unsafe fn goto_if_2(&self, condition: Ptr<Node>, label: Ptr<GraphAssemblerLabel0>) {
        let hint: BranchHint = if label.is_deferred() { BranchHint::False } else { BranchHint::None };
        self.goto_if_with_hint_2(condition, label, hint);
    }

    pub unsafe fn goto_if_node_small_vector(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerDynamicLabel>,
        vars: Ptr<SmallVector<Ptr<Node>, 4>>,
    ) {
        let hint: BranchHint = if label.is_deferred() { BranchHint::False } else { BranchHint::None };
        rt::object!(
            SmallVector<Ptr<Node>, 4>,
            t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(vars)
        );
        self.goto_if_with_hint_node(condition, label, hint, t);
    }

    pub unsafe fn goto_if_graph_assembler_label(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel<2>>,
        vars: TNode<Object>,
        vars_2: TNode<Boolean>,
    ) {
        let hint: BranchHint = if label.is_deferred() { BranchHint::False } else { BranchHint::None };
        self.goto_if_with_hint_branch_hint(condition, label, hint, vars, vars_2);
    }

    pub unsafe fn goto_if_node(
        &self,
        condition: Ptr<Node>,
        label: Ptr<GraphAssemblerLabel<3>>,
        vars: Ptr<Node>,
        vars_2: Ptr<Node>,
        vars_3: Ptr<Node>,
    ) {
        let hint: BranchHint = if label.is_deferred() { BranchHint::False } else { BranchHint::None };
        self.goto_if_with_hint_graph_assembler_label(condition, label, hint, vars, vars_2, vars_3);
    }

    pub unsafe fn goto_if_not_node(&self, condition: Ptr<Node>, label: Ptr<GraphAssemblerLabel0>) {
        let hint: BranchHint = if label.is_deferred() { BranchHint::True } else { BranchHint::None };
        self.goto_if_not_with_hint_node(condition, label, hint);
    }

    pub unsafe fn call_object(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        first_arg: Ptr<Node>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Context>,
    ) -> TNode<Object> {
        let op = self.common().call(call_descriptor);
        self.call_operator_object(op, first_arg, args, args_2, args_3, args_4, args_5)
    }

    pub unsafe fn call_node(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        first_arg: Ptr<Node>,
        args: Ptr<Node>,
    ) -> TNode<Object> {
        let op = self.common().call(call_descriptor);
        self.call_operator_node(op, first_arg, args)
    }

    pub unsafe fn call_operator_object(
        &self,
        op: Ptr<Operator>,
        first_arg: Ptr<Node>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Context>,
    ) -> TNode<Object> {
        let mut args_array: [Ptr<Node>; 8] = [
            first_arg,
            args.to_node_ptr(),
            args_2.to_node_ptr(),
            args_3.to_node_ptr(),
            args_4.to_node_ptr(),
            args_5.to_node_ptr(),
            self.effect().to_node_ptr(),
            self.control().to_node_ptr(),
        ];
        let size = ((1usize + 5) as i32).wrapping_add(op.effect_input_count()).wrapping_add(op.control_input_count());
        self.call_operator_i32(op, size, args_array.p().cast())
    }

    pub unsafe fn call_operator_node(&self, op: Ptr<Operator>, first_arg: Ptr<Node>, args: Ptr<Node>) -> TNode<Object> {
        let mut args_array: [Ptr<Node>; 4] =
            [first_arg, args, self.effect().to_node_ptr(), self.control().to_node_ptr()];
        let size = ((1usize + 1) as i32).wrapping_add(op.effect_input_count()).wrapping_add(op.control_input_count());
        self.call_operator_i32(op, size, args_array.p().cast())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler {
    pub base: GraphAssembler,
    pub broker: Ptr<JSHeapBroker>,
    pub jsgraph: Ptr<JSGraph>,
    pub to_number_operator: SetOncePointer<Operator>,
    pub outermost_catch_scope: CatchScope,
    pub outermost_handler: Ptr<Node>,
    pub catch_scope: Ptr<CatchScope>,
}

rt::derives!(JSGraphAssembler, base: GraphAssembler);

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JS_GRAPH_ASSEMBLER_VTABLE));
        self.outermost_catch_scope.destroy();
        GraphAssembler::destroy(self);
    }
}

/// A catch scope represents a single catch handler. The handler can be
/// custom catch logic within the reduction itself; or a catch handler in the
/// outside graph into which the reduction will be integrated (in this case
/// the scope is called 'outermost').
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchScope {
    pub gasm: Ptr<JSGraphAssembler>,
    pub parent: Ptr<CatchScope>,
    pub has_handler: bool,
    pub if_exception_nodes: NodeVector,
}

impl CatchScope {
    /// Only used to partially construct the outermost scope.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self { gasm: Ptr::null(), parent: Ptr::null(), has_handler: false, if_exception_nodes: NodeVector::new(zone) }
    }

    /// For all inner scopes.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, gasm: Ptr<JSGraphAssembler>) {
        self.m().gasm = gasm;
        self.m().parent = gasm.catch_scope;
        self.m().has_handler = true;
        self.m().if_exception_nodes = NodeVector::new(zone);
        rt::dcheck!(!self.gasm.is_null());
        self.gasm.m().catch_scope = self.p();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.gasm.m().catch_scope = self.parent; }

    #[inline]
    pub unsafe fn outermost(ret: Ptr<Self>, zone: Ptr<Zone>) { *ret.m() = Self::new(zone); }

    #[inline]
    pub unsafe fn inner(ret: Ptr<Self>, zone: Ptr<Zone>, gasm: Ptr<JSGraphAssembler>) { ret.construct(zone, gasm); }

    #[inline]
    pub unsafe fn has_handler(&self) -> bool { self.has_handler }

    /// Should only be used to initialize the outermost scope (inner scopes
    /// always have a handler and are passed the gasm pointer at construction).
    #[inline]
    pub unsafe fn set_has_handler(&self, v: bool) {
        // DCHECK(is_outermost());
        self.m().has_handler = v;
    }

    #[inline]
    pub unsafe fn set_gasm(&self, v: Ptr<JSGraphAssembler>) {
        // DCHECK(is_outermost());
        rt::dcheck!(!v.is_null());
        self.m().gasm = v;
    }

    #[inline]
    pub unsafe fn has_exceptional_control_flow(&self) -> bool { !self.if_exception_nodes.empty() }

    #[inline]
    pub unsafe fn register_if_exception_node(&self, if_exception: Ptr<Node>) {
        rt::dcheck!(self.has_handler());
        self.if_exception_nodes.push_back_copy(if_exception.p());
    }

    #[inline]
    pub unsafe fn merge_exceptional_paths(
        &self,
        exception_out: Ptr<TNode<Object>>,
        effect_out: Ptr<Effect>,
        control_out: Ptr<Control>,
    ) {
        rt::dcheck!(self.has_handler());
        rt::dcheck!(self.has_exceptional_control_flow());
        let size = self.if_exception_nodes.size() as i32;
        if size == 1 {
            // No merge needed.
            let e = *self.if_exception_nodes.at_mut(0);
            *exception_out.m() = TNode::unchecked_cast(e);
            *effect_out.m() = Effect::new(e);
            *control_out.m() = Control::new(e);
        } else {
            rt::dcheck!(size > 1);
            let merge = self.gasm.graph().new_node_with_input_count(
                self.gasm.common().merge(size),
                size,
                self.if_exception_nodes.data_mut(),
                false,
            );
            // These phis additionally take {merge} as an input. Temporarily add
            // it to the list.
            self.if_exception_nodes.push_back_copy(merge.p());
            let size_with_merge = self.if_exception_nodes.size() as i32;
            let ephi = self.gasm.graph().new_node_with_input_count(
                self.gasm.common().effect_phi(size),
                size_with_merge,
                self.if_exception_nodes.data_mut(),
                false,
            );
            let phi = self.gasm.graph().new_node_with_input_count(
                self.gasm.common().phi(MachineRepresentation::Tagged, size),
                size_with_merge,
                self.if_exception_nodes.data_mut(),
                false,
            );
            self.if_exception_nodes.pop_back();
            *exception_out.m() = TNode::unchecked_cast(phi);
            *effect_out.m() = Effect::new(ephi);
            *control_out.m() = Control::new(merge);
        }
    }
}

impl rt::Destroy for CatchScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScope) { CatchScope::destroy(&*this) }
}

/// TODO(jgruber): Currently IfBuilder0 and IfBuilder1 are implemented as
/// separate classes. If, in the future, we encounter additional use cases that
/// return more than 1 value, we should merge these back into a single variadic
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfBuilder0 {
    pub gasm: Ptr<JSGraphAssembler>,
    pub cond: TNode<Boolean>,
    pub negate_cond: bool,
    pub initial_effect: Effect,
    pub initial_control: Control,
    pub hint: BranchHint,
    pub then_body: function_6,
    pub else_body: function_6,
}

impl IfBuilder0 {
    #[inline]
    pub unsafe fn new(gasm: Ptr<JSGraphAssembler>, cond: TNode<Boolean>, negate_cond: bool) -> Self {
        Self {
            gasm,
            cond,
            negate_cond,
            initial_effect: gasm.effect(),
            initial_control: gasm.control(),
            hint: BranchHint::None,
            then_body: function_6::new(),
            else_body: function_6::new(),
        }
    }

    #[inline]
    pub unsafe fn expect_true(&self) -> Ptr<Self> {
        // DCHECK_EQ(hint, BranchHint::kNone);
        self.m().hint = BranchHint::True;
        self.p()
    }

    #[inline]
    pub unsafe fn expect_false(&self) -> Ptr<Self> {
        // DCHECK_EQ(hint, BranchHint::kNone);
        self.m().hint = BranchHint::False;
        self.p()
    }

    #[inline]
    pub unsafe fn then(&self, body: Ptr<function_6>) -> Ptr<Self> {
        self.then_body.assign(body);
        self.p()
    }

    #[inline]
    pub unsafe fn else_(&self, body: Ptr<function_6>) -> Ptr<Self> {
        self.else_body.assign(body);
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            // Ensure correct usage: effect/control must not have been modified while
            // the IfBuilder0 instance is alive.
            // DCHECK_EQ(gasm->effect(), initial_effect);
            // DCHECK_EQ(gasm->control(), initial_control);
            // Unlike IfBuilder1, this supports an empty then or else body. This is
            // possible since the merge does not take any value inputs.
            // DCHECK(then_body || else_body);
            if self.negate_cond {
                swap_fn(self.then_body.p(), self.else_body.p());
            }
            rt::local!(if_true, GraphAssemblerLabel0);
            if matches!(self.hint, BranchHint::False) {
                self.gasm.make_deferred_label(if_true);
            } else {
                self.gasm.make_label(if_true);
            }
            rt::local!(if_false, GraphAssemblerLabel0);
            if matches!(self.hint, BranchHint::True) {
                self.gasm.make_deferred_label(if_false);
            } else {
                self.gasm.make_label(if_false);
            }
            rt::local!(GraphAssemblerLabel0, merge = self.gasm.make_label());
            if !matches!(self.hint, BranchHint::None) {
                self.gasm.branch_with_hint_node(self.cond.to_node_ptr(), if_true, if_false, self.hint);
            } else {
                self.gasm.branch(self.cond.to_node_ptr(), if_true, if_false);
            }
            self.gasm.bind_0(if_true);
            if self.then_body.to_bool() {
                self.then_body.call();
            }
            if self.gasm.has_active_block() {
                self.gasm.goto_graph_assembler_label(merge);
            }
            self.gasm.bind_0(if_false);
            if self.else_body.to_bool() {
                self.else_body.call();
            }
            if self.gasm.has_active_block() {
                self.gasm.goto_graph_assembler_label(merge);
            }
            self.gasm.bind_0(merge);
        }
        self.else_body.destroy();
        self.then_body.destroy();
    }
}

impl rt::Destroy for IfBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut IfBuilder0) { IfBuilder0::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfBuilder1<T, Cond> {
    pub gasm: Ptr<JSGraphAssembler>,
    pub cond: TNode<Cond>,
    pub negate_cond: bool,
    pub hint: BranchHint,
    pub then_body: function_3<TNode<T>>,
    pub else_body: function_3<TNode<T>>,
    pub _of: PhantomData<(T, Cond)>,
}

impl<T: Copy, Cond: Copy> IfBuilder1<T, Cond> {
    #[inline]
    pub unsafe fn new(gasm: Ptr<JSGraphAssembler>, cond: TNode<Cond>, negate_cond: bool) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        Self {
            gasm,
            cond,
            negate_cond,
            hint: BranchHint::None,
            then_body: function_3::<TNode<T>>::new(),
            else_body: function_3::<TNode<T>>::new(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expect_true(&self) -> Ptr<Self> {
        // DCHECK_EQ(hint, BranchHint::kNone);
        self.m().hint = BranchHint::True;
        self.p()
    }

    #[inline]
    pub unsafe fn expect_false(&self) -> Ptr<Self> {
        // DCHECK_EQ(hint, BranchHint::kNone);
        self.m().hint = BranchHint::False;
        self.p()
    }

    #[inline]
    pub unsafe fn then(&self, body: Ptr<function_3<TNode<T>>>) -> Ptr<Self>
    where
        function_3<TNode<T>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2,
    {
        self.then_body.assign(body);
        self.p()
    }

    #[inline]
    pub unsafe fn else_(&self, body: Ptr<function_3<TNode<T>>>) -> Ptr<Self>
    where
        function_3<TNode<T>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2,
    {
        self.else_body.assign(body);
        self.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3,
    {
        self.else_body.destroy();
        self.then_body.destroy();
    }
}

impl<T: Copy> IfBuilder1<T, Word32T> {
    #[inline]
    pub unsafe fn value<const N: u8>(&self) -> TNode<T> {
        // DCHECK(then_body);
        // DCHECK(else_body);
        if self.negate_cond {
            swap(self.then_body.p(), self.else_body.p());
        }
        rt::local!(if_true, GraphAssemblerLabel0);
        if matches!(self.hint, BranchHint::False) {
            self.gasm.make_deferred_label(if_true);
        } else {
            self.gasm.make_label(if_true);
        }
        rt::local!(if_false, GraphAssemblerLabel0);
        if matches!(self.hint, BranchHint::True) {
            self.gasm.make_deferred_label(if_false);
        } else {
            self.gasm.make_label(if_false);
        }
        rt::local!(GraphAssemblerLabel<1>, mut merge = self.gasm.make_label_with_rep(MachineRepresentation::from_raw(N)));
        self.gasm.machine_branch(self.cond, if_true, if_false, self.hint);
        self.gasm.bind_0(if_true);
        let then_result = self.then_body.call();
        if self.gasm.has_active_block() {
            self.gasm.goto::<TNode<T>>(merge.p(), then_result);
        }
        self.gasm.bind_0(if_false);
        let else_result = self.else_body.call();
        if self.gasm.has_active_block() {
            self.gasm.goto::<TNode<T>>(merge.p(), else_result);
        }
        self.gasm.bind::<1>(merge.p());
        merge.phi_at_as::<T>(0)
    }
}

impl<T: Copy> IfBuilder1<T, Boolean> {
    #[inline]
    pub unsafe fn value<const N: u8>(&self) -> TNode<T> {
        // DCHECK(then_body);
        // DCHECK(else_body);
        if self.negate_cond {
            swap(self.then_body.p(), self.else_body.p());
        }
        rt::local!(if_true, GraphAssemblerLabel0);
        if matches!(self.hint, BranchHint::False) {
            self.gasm.make_deferred_label(if_true);
        } else {
            self.gasm.make_label(if_true);
        }
        rt::local!(if_false, GraphAssemblerLabel0);
        if matches!(self.hint, BranchHint::True) {
            self.gasm.make_deferred_label(if_false);
        } else {
            self.gasm.make_label(if_false);
        }
        rt::local!(GraphAssemblerLabel<1>, mut merge = self.gasm.make_label_with_rep(MachineRepresentation::from_raw(N)));
        if !matches!(self.hint, BranchHint::None) {
            self.gasm.branch_with_hint_node(self.cond.to_node_ptr(), if_true, if_false, self.hint);
        } else {
            self.gasm.branch(self.cond.to_node_ptr(), if_true, if_false);
        }
        self.gasm.bind_0(if_true);
        let then_result = self.then_body.call();
        if self.gasm.has_active_block() {
            self.gasm.goto::<TNode<T>>(merge.p(), then_result);
        }
        self.gasm.bind_0(if_false);
        let else_result = self.else_body.call();
        if self.gasm.has_active_block() {
            self.gasm.goto::<TNode<T>>(merge.p(), else_result);
        }
        self.gasm.bind::<1>(merge.p());
        merge.phi_at_as::<T>(0)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Cond: Copy> rt::Destroy for IfBuilder1<T, Cond>
where
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut IfBuilder1<T, Cond>) { IfBuilder1::<T, Cond>::destroy(&*this) }
}

impl JSGraphAssembler {
    /// Constructs a JSGraphAssembler. If {schedule} is not null, the graph
    /// assembler will maintain the schedule as it updates blocks.
    #[inline]
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        jsgraph: Ptr<JSGraph>,
        zone: Ptr<Zone>,
        branch_semantics: BranchSemantics,
        node_changed_callback: Ptr<
            optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>,
        >,
        mark_loop_exits: bool,
    ) {
        {
            rt::object!(t = optional::<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>::construct_copy_optional(node_changed_callback));
            GraphAssembler::construct(self, jsgraph.cast(), zone, branch_semantics, t, mark_loop_exits);
        }
        self.m().vptr = Ptr::new(rt::table!(JS_GRAPH_ASSEMBLER_VTABLE));
        self.m().broker = broker;
        self.m().jsgraph = jsgraph;
        self.m().to_number_operator = SetOncePointer::<Operator>::new();
        CatchScope::outermost(self.outermost_catch_scope.p(), zone);
        self.m().catch_scope = self.outermost_catch_scope.p();
        self.outermost_catch_scope.set_gasm(self.p());
    }

    #[inline]
    pub unsafe fn load_field<T: Copy>(&self, access: Ptr<FieldAccess>, object: TNode<HeapObject>) -> TNode<T> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::unchecked_cast(self.load_field_node(access, object.to_node_ptr()))
    }

    #[inline]
    // DCHECK_EQ(use_info.type_check(), TypeCheckKind::kNone);
    pub unsafe fn enter_machine_graph<T: Copy, U: Copy>(&self, input: TNode<U>, use_info: UseInfo) -> TNode<T> {
        self.add_node_as::<T>(self.graph().new_node_operator_t_node(self.common().enter_machine_graph(use_info), input))
    }

    #[inline]
    pub unsafe fn exit_machine_graph<T: Copy, U: Copy>(
        &self,
        input: TNode<U>,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode<T> {
        self.add_node_as::<T>(
            self.graph()
                .new_node_operator_t_node(self.common().exit_machine_graph(output_representation, output_type), input),
        )
    }

    #[inline]
    pub unsafe fn select_if<T: Copy>(&self, ret: Ptr<IfBuilder1<T, Boolean>>, cond: TNode<Boolean>)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        *ret.m() = IfBuilder1::<T, Boolean>::new(self.p(), cond, false);
    }

    #[inline]
    pub unsafe fn machine_select_if<T: Copy>(&self, ret: Ptr<IfBuilder1<T, Word32T>>, cond: TNode<Word32T>)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        *ret.m() = IfBuilder1::<T, Word32T>::new(self.p(), cond, false);
    }

    #[inline]
    pub unsafe fn load_element(
        &self,
        access: Ptr<ElementAccess>,
        object: TNode<HeapObject>,
        index: TNode<Number>,
    ) -> TNode<Object> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::unchecked_cast(self.load_element_node(access, object.to_node_ptr(), index.to_node_ptr()))
    }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph().javascript() }

    #[inline]
    pub unsafe fn catch_scope(&self) -> Ptr<CatchScope> { self.catch_scope }

    #[inline]
    pub unsafe fn outermost_handler(&self) -> Ptr<Node> { self.outermost_handler }

    /// TODO(jgruber): Currently, it's the responsibility of the developer to note
    /// which operations may throw and appropriately wrap these in a call to
    /// may_throw (see e.g. js_call3 and CallRuntime2). A more methodical approach
    /// would be good.
    #[inline]
    pub unsafe fn may_throw(&self, body: Ptr<function_3<TNode<Object>>>) -> TNode<Object> {
        let result = body.call();
        if self.catch_scope().has_handler() {
            // The if_exception node is later merged into the outer graph.
            // Note: AddNode is intentionally not called since effect and control
            // should not be updated.
            let if_exception =
                self.graph().new_node_control_effect(self.common().if_exception(), self.effect(), self.control());
            self.catch_scope().register_if_exception_node(if_exception);
            // Control resumes here.
            self.add_node(self.graph().new_node_operator_control(self.common().if_success(), self.control()));
        }
        result
    }

    #[inline]
    pub unsafe fn if_(&self, ret: Ptr<IfBuilder0>, cond: TNode<Boolean>) {
        *ret.m() = IfBuilder0::new(self.p(), cond, false);
    }

    #[inline]
    pub unsafe fn if_not(&self, ret: Ptr<IfBuilder0>, cond: TNode<Boolean>) {
        *ret.m() = IfBuilder0::new(self.p(), cond, true);
    }

    #[inline]
    pub unsafe fn machine_select(
        &self,
        cond: TNode<Word32T>,
        true_value: TNode<UintPtrT>,
        false_value: TNode<UintPtrT>,
        hint: BranchHint,
    ) -> TNode<UintPtrT> {
        TNode::unchecked_cast(self.add_node(self.graph().new_node_uint_ptr_t(
            self.common().select(WordT::MACHINE_REPRESENTATION, hint, BranchSemantics::Machine),
            cond,
            true_value,
            false_value,
        )))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssemblerVtable {
    pub destroy: unsafe fn(*mut JSGraphAssembler),
    pub delete: unsafe fn(*mut JSGraphAssembler),
    pub simplified: unsafe fn(*mut JSGraphAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for JSGraphAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler) { JSGraphAssembler::destroy(&*this) }
}

pub static JS_GRAPH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<JSGraphAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSGraphAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        simplified: |p0| unsafe {
            let p_ = (*p0).simplified();
            p_.raw()
        },
    },
},));

// For TNode types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInlineReduction {
    pub gasm: Ptr<GraphAssembler>,
}

impl BlockInlineReduction {
    #[inline]
    pub unsafe fn new(gasm: Ptr<GraphAssembler>) -> Self {
        let this = Self { gasm };
        rt::dcheck!(!this.gasm.inline_reductions_blocked);
        this.gasm.m().inline_reductions_blocked = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.gasm.inline_reductions_blocked);
        self.gasm.m().inline_reductions_blocked = false;
    }
}

impl rt::Destroy for BlockInlineReduction {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockInlineReduction) { BlockInlineReduction::destroy(&*this) }
}

impl GraphAssembler {
    /// Constructs a GraphAssembler. If {schedule} is not null, the graph assembler
    /// will maintain the schedule as it updates blocks.
    pub unsafe fn construct(
        &self,
        mcgraph: Ptr<MachineGraph>,
        zone: Ptr<Zone>,
        default_branch_semantics: BranchSemantics,
        node_changed_callback: Ptr<
            optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>,
        >,
        mark_loop_exits: bool,
    ) {
        self.m().vptr = Ptr::new(rt::table!(GRAPH_ASSEMBLER_VTABLE));
        self.m().temp_zone = zone;
        self.m().mcgraph = mcgraph;
        self.m().default_branch_semantics = default_branch_semantics;
        self.m().effect = Ptr::null();
        self.m().control = Ptr::null();
        self.node_changed_callback.construct_copy_optional(node_changed_callback);
        self.m().inline_reducers = ZoneVector::<Ptr<Reducer>>::new(zone);
        self.m().inline_reductions_blocked = false;
        self.m().loop_nesting_level = 0;
        self.m().loop_headers = ZoneVector::<Ptr<Ptr<Node>>>::new(zone);
        self.m().mark_loop_exits = mark_loop_exits;
        rt::dcheck!(!matches!(self.default_branch_semantics, BranchSemantics::Unspecified));
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GRAPH_ASSEMBLER_VTABLE));
        rt::dcheck!(self.loop_nesting_level == 0);
        self.node_changed_callback.destroy();
    }

    /// Value creation.
    pub unsafe fn int_ptr_constant(&self, value: isize) -> Ptr<Node> {
        self.add_cloned_node(self.mcgraph().int_ptr_constant(value))
    }

    pub unsafe fn uint_ptr_constant(&self, value: usize) -> TNode<UintPtrT> {
        TNode::unchecked_cast(self.mcgraph().uint_ptr_constant(value))
    }

    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Node> {
        self.add_cloned_node(self.mcgraph().int32_constant(value))
    }

    pub unsafe fn uint32_constant(&self, value: u32) -> TNode<Uint32T> {
        TNode::unchecked_cast(self.mcgraph().uint32_constant(value))
    }

    pub unsafe fn int64_constant(&self, value: isize) -> Ptr<Node> {
        self.add_cloned_node(self.mcgraph().int64_constant(value))
    }

    pub unsafe fn uint64_constant(&self, value: usize) -> Ptr<Node> {
        self.add_cloned_node(self.mcgraph().uint64_constant(value))
    }

    pub unsafe fn unique_int_ptr_constant(&self, value: isize) -> Ptr<Node> {
        self.add_node(self.graph().new_node_2(if self.machine().is64() {
            self.common().int64_constant(value)
        } else {
            self.common().int32_constant(value as i32)
        }))
    }
}

impl JSGraphAssembler {
    pub unsafe fn smi_constant(&self, value: i32) -> TNode<Smi> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().smi_constant(value)))
    }
}

impl GraphAssembler {
    pub unsafe fn float64_constant(&self, value: f64) -> Ptr<Node> {
        self.add_cloned_node(self.mcgraph().float64_constant(value))
    }
}

impl JSGraphAssembler {
    pub unsafe fn heap_constant(&self, object: Handle_2<HeapObject>) -> TNode<HeapObject> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().heap_constant_no_hole(object)))
    }

    pub unsafe fn constant(&self, ref_: ObjectRef) -> TNode<Object> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().constant_no_hole_object_ref(ref_, self.broker())))
    }

    pub unsafe fn number_constant(&self, value: f64) -> TNode<Number> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().constant_no_hole(value)))
    }
}

impl GraphAssembler {
    pub unsafe fn external_constant(&self, ref_: ExternalReference) -> Ptr<Node> {
        self.add_cloned_node(self.mcgraph().external_constant(ref_))
    }

    pub unsafe fn isolate_field(&self, id: IsolateFieldId) -> Ptr<Node> {
        self.external_constant(ExternalReference::create(id))
    }

    pub unsafe fn parameter(&self, index: i32) -> Ptr<Node> {
        self.add_node(
            self.graph().new_node_with_node(self.common().parameter(index, Ptr::null()), self.graph().start()),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn c_entry_stub_constant(&self, result_size: i32) -> Ptr<Node> {
        self.add_cloned_node(self.jsgraph().c_entry_stub_constant(result_size, ArgvMode::Stack, false))
    }
}

impl GraphAssembler {
    pub unsafe fn load_frame_pointer(&self) -> Ptr<Node> {
        self.add_node(self.graph().new_node_2(self.machine().load_frame_pointer()))
    }

    pub unsafe fn load_root_register(&self) -> Ptr<Node> {
        self.add_node(self.graph().new_node_2(self.machine().load_root_register()))
    }

    pub unsafe fn load_stack_pointer(&self) -> Ptr<Node> {
        self.add_node(self.graph().new_node_operator_effect(self.machine().load_stack_pointer(), self.effect()))
    }

    pub unsafe fn set_stack_pointer(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_operator(
            self.machine().set_stack_pointer(),
            node,
            self.effect(),
        ))
    }

    pub unsafe fn load_heap_number_value(&self, heap_number: Ptr<Node>) -> Ptr<Node> {
        self.load(
            MachineType::Float64(),
            heap_number,
            self.int_ptr_constant((offset_of!(HeapNumber, value) - HEAP_OBJECT_TAG as usize) as isize),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn allocate_in_old_generation_stub_constant(&self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(
            self.add_cloned_node(self.jsgraph().allocate_in_old_generation_stub_constant().to_node_ptr()),
        )
    }

    pub unsafe fn allocate_in_young_generation_stub_constant(&self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(
            self.add_cloned_node(self.jsgraph().allocate_in_young_generation_stub_constant().to_node_ptr()),
        )
    }

    pub unsafe fn bigint_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().bigint_map_constant().to_node_ptr()))
    }

    pub unsafe fn boolean_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().boolean_map_constant().to_node_ptr()))
    }

    pub unsafe fn context_cell_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().context_cell_map_constant().to_node_ptr()))
    }

    pub unsafe fn empty_string_constant(&self) -> TNode<String> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().empty_string_constant().to_node_ptr()))
    }

    pub unsafe fn external_object_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().external_object_map_constant().to_node_ptr()))
    }

    pub unsafe fn false_constant(&self) -> TNode<Boolean> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().false_constant().to_node_ptr()))
    }

    pub unsafe fn fixed_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().fixed_array_map_constant().to_node_ptr()))
    }

    pub unsafe fn fixed_double_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().fixed_double_array_map_constant().to_node_ptr()))
    }

    pub unsafe fn heap_number_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().heap_number_map_constant().to_node_ptr()))
    }

    pub unsafe fn minus_one_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().minus_one_constant().to_node_ptr()))
    }

    pub unsafe fn nan_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().nan_constant().to_node_ptr()))
    }

    pub unsafe fn no_context_constant(&self) -> TNode<Object> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().no_context_constant().to_node_ptr()))
    }

    pub unsafe fn null_constant(&self) -> TNode<Null> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().null_constant().to_node_ptr()))
    }

    pub unsafe fn one_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().one_constant().to_node_ptr()))
    }

    pub unsafe fn plain_primitive_to_number_builtin_constant(&self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(
            self.add_cloned_node(self.jsgraph().plain_primitive_to_number_builtin_constant().to_node_ptr()),
        )
    }

    pub unsafe fn the_hole_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().the_hole_constant().to_node_ptr()))
    }

    pub unsafe fn to_number_builtin_constant(&self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().to_number_builtin_constant().to_node_ptr()))
    }

    pub unsafe fn true_constant(&self) -> TNode<Boolean> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().true_constant().to_node_ptr()))
    }

    pub unsafe fn undefined_constant(&self) -> TNode<Undefined> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().undefined_constant().to_node_ptr()))
    }

    pub unsafe fn wasm_allocate_in_old_generation_stub_constant(&self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(
            self.add_cloned_node(self.jsgraph().wasm_allocate_in_old_generation_stub_constant().to_node_ptr()),
        )
    }

    pub unsafe fn wasm_allocate_in_young_generation_stub_constant(&self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(
            self.add_cloned_node(self.jsgraph().wasm_allocate_in_young_generation_stub_constant().to_node_ptr()),
        )
    }

    pub unsafe fn weak_fixed_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().weak_fixed_array_map_constant().to_node_ptr()))
    }

    pub unsafe fn zero_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(self.add_cloned_node(self.jsgraph().zero_constant().to_node_ptr()))
    }

    pub unsafe fn is_allocate_in_old_generation_stub(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(
                value,
                TNode::<Object>::from_t_node_instruction_stream(self.allocate_in_old_generation_stub_constant()),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_allocate_in_young_generation_stub(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(
                value,
                TNode::<Object>::from_t_node_instruction_stream(self.allocate_in_young_generation_stub_constant()),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_bigint_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.bigint_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_boolean_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.boolean_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_context_cell_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.context_cell_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_empty_string(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_string(self.empty_string_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_external_object_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.external_object_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_false(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_boolean(self.false_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_fixed_array_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.fixed_array_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_fixed_double_array_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.fixed_double_array_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_heap_number_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.heap_number_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_minus_one(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_number(self.minus_one_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_nan(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(self.reference_equal(value, TNode::from_t_node_number(self.nan_constant())).to_node_ptr())
    }

    pub unsafe fn is_no_context(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(self.reference_equal(value, self.no_context_constant()).to_node_ptr())
    }

    pub unsafe fn is_null(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::<Object>::from_t_node_null(self.null_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_one(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(self.reference_equal(value, TNode::from_t_node_number(self.one_constant())).to_node_ptr())
    }

    pub unsafe fn is_plain_primitive_to_number_builtin(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(
                value,
                TNode::<Object>::from_t_node_instruction_stream(self.plain_primitive_to_number_builtin_constant()),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_the_hole(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::<Object>::from_t_node_hole(self.the_hole_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_to_number_builtin(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(
                value,
                TNode::<Object>::from_t_node_instruction_stream(self.to_number_builtin_constant()),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_true(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_boolean(self.true_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_undefined(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_undefined(self.undefined_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_wasm_allocate_in_old_generation_stub(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(
                value,
                TNode::<Object>::from_t_node_instruction_stream(self.wasm_allocate_in_old_generation_stub_constant()),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_wasm_allocate_in_young_generation_stub(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(
                value,
                TNode::<Object>::from_t_node_instruction_stream(self.wasm_allocate_in_young_generation_stub_constant()),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_weak_fixed_array_map(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_map(self.weak_fixed_array_map_constant())).to_node_ptr(),
        )
    }

    pub unsafe fn is_zero(&self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            self.reference_equal(value, TNode::from_t_node_number(self.zero_constant())).to_node_ptr(),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn bitcast_float32_to_int32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().bitcast_float32_to_int32(), input))
    }

    pub unsafe fn bitcast_float64_to_int64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().bitcast_float64_to_int64(), input))
    }

    pub unsafe fn bitcast_int32_to_float32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().bitcast_int32_to_float32(), input))
    }

    pub unsafe fn bitcast_int64_to_float64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().bitcast_int64_to_float64(), input))
    }

    pub unsafe fn change_float32_to_float64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_float32_to_float64(), input))
    }

    pub unsafe fn change_float64_to_int32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_float64_to_int32(), input))
    }

    pub unsafe fn change_float64_to_int64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_float64_to_int64(), input))
    }

    pub unsafe fn change_float64_to_uint32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_float64_to_uint32(), input))
    }

    pub unsafe fn change_float64_to_uint64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_float64_to_uint64(), input))
    }

    pub unsafe fn change_int32_to_float64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_int32_to_float64(), input))
    }

    pub unsafe fn change_int32_to_int64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_int32_to_int64(), input))
    }

    pub unsafe fn change_int64_to_float64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_int64_to_float64(), input))
    }

    pub unsafe fn change_uint32_to_float64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_uint32_to_float64(), input))
    }

    pub unsafe fn change_uint32_to_uint64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().change_uint32_to_uint64(), input))
    }

    pub unsafe fn float64_abs(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().float64_abs(), input))
    }

    pub unsafe fn float64_extract_high_word32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().float64_extract_high_word32(), input))
    }

    pub unsafe fn float64_extract_low_word32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().float64_extract_low_word32(), input))
    }

    pub unsafe fn float64_silence_nan(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().float64_silence_nan(), input))
    }

    pub unsafe fn round_float64_to_int32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().round_float64_to_int32(), input))
    }

    pub unsafe fn round_int32_to_float32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().round_int32_to_float32(), input))
    }

    pub unsafe fn truncate_float64_to_float32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().truncate_float64_to_float32(), input))
    }

    pub unsafe fn truncate_float64_to_word32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().truncate_float64_to_word32(), input))
    }

    pub unsafe fn truncate_int64_to_int32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().truncate_int64_to_int32(), input))
    }

    pub unsafe fn try_truncate_float64_to_int32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().try_truncate_float64_to_int32(), input))
    }

    pub unsafe fn try_truncate_float64_to_int64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().try_truncate_float64_to_int64(), input))
    }

    pub unsafe fn try_truncate_float64_to_uint32(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().try_truncate_float64_to_uint32(), input))
    }

    pub unsafe fn try_truncate_float64_to_uint64(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().try_truncate_float64_to_uint64(), input))
    }

    pub unsafe fn word32_reverse_bytes(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().word32_reverse_bytes(), input))
    }

    pub unsafe fn word64_reverse_bytes(&self, input: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().word64_reverse_bytes(), input))
    }

    pub unsafe fn float64_add(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_add(), left, right))
    }

    pub unsafe fn float64_div(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_div(), left, right))
    }

    pub unsafe fn float64_equal(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_equal(), left, right))
    }

    pub unsafe fn float64_insert_high_word32(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_insert_high_word32(), left, right))
    }

    pub unsafe fn float64_insert_low_word32(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_insert_low_word32(), left, right))
    }

    pub unsafe fn float64_less_than(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), left, right))
    }

    pub unsafe fn float64_less_than_or_equal(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_less_than_or_equal(), left, right))
    }

    pub unsafe fn float64_max(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_max(), left, right))
    }

    pub unsafe fn float64_min(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_min(), left, right))
    }

    pub unsafe fn float64_mod(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_mod(), left, right))
    }

    pub unsafe fn float64_sub(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().float64_sub(), left, right))
    }

    pub unsafe fn int32_add(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int32_add(), left, right))
    }

    pub unsafe fn int32_less_than(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), left, right))
    }

    pub unsafe fn int32_less_than_or_equal(
        &self,
        left: SloppyTNode<Int32T>,
        right: SloppyTNode<Int32T>,
    ) -> TNode<BoolT> {
        self.add_node_as::<BoolT>(self.graph().new_node_sloppy_t_node(
            self.machine().int32_less_than_or_equal(),
            left,
            right,
        ))
    }

    pub unsafe fn int32_mul(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int32_mul(), left, right))
    }

    pub unsafe fn int32_sub(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int32_sub(), left, right))
    }

    pub unsafe fn int64_add(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int64_add(), left, right))
    }

    pub unsafe fn int64_sub(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int64_sub(), left, right))
    }

    pub unsafe fn int_add(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int_add(), left, right))
    }

    pub unsafe fn int_less_than(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int_less_than(), left, right))
    }

    pub unsafe fn int_mul(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int_mul(), left, right))
    }

    pub unsafe fn int_sub(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().int_sub(), left, right))
    }

    pub unsafe fn uint32_less_than(&self, left: SloppyTNode<Uint32T>, right: SloppyTNode<Uint32T>) -> TNode<BoolT> {
        self.add_node_as::<BoolT>(self.graph().new_node_sloppy_t_node(self.machine().uint32_less_than(), left, right))
    }

    pub unsafe fn uint32_less_than_or_equal(
        &self,
        left: SloppyTNode<Uint32T>,
        right: SloppyTNode<Uint32T>,
    ) -> TNode<BoolT> {
        self.add_node_as::<BoolT>(self.graph().new_node_sloppy_t_node(
            self.machine().uint32_less_than_or_equal(),
            left,
            right,
        ))
    }

    pub unsafe fn uint64_less_than(&self, left: SloppyTNode<Uint64T>, right: SloppyTNode<Uint64T>) -> TNode<BoolT> {
        self.add_node_as::<BoolT>(self.graph().new_node_sloppy_t_node(self.machine().uint64_less_than(), left, right))
    }

    pub unsafe fn uint64_less_than_or_equal(
        &self,
        left: SloppyTNode<Uint64T>,
        right: SloppyTNode<Uint64T>,
    ) -> TNode<BoolT> {
        self.add_node_as::<BoolT>(self.graph().new_node_sloppy_t_node(
            self.machine().uint64_less_than_or_equal(),
            left,
            right,
        ))
    }

    pub unsafe fn uint_less_than(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().uint_less_than(), left, right))
    }

    pub unsafe fn word32_and(&self, left: SloppyTNode<Word32T>, right: SloppyTNode<Word32T>) -> TNode<Word32T> {
        self.add_node_as::<Word32T>(self.graph().new_node_sloppy_t_node(self.machine().word32_and(), left, right))
    }

    pub unsafe fn word32_equal(&self, left: SloppyTNode<Word32T>, right: SloppyTNode<Word32T>) -> TNode<BoolT> {
        self.add_node_as::<BoolT>(self.graph().new_node_sloppy_t_node(self.machine().word32_equal(), left, right))
    }

    pub unsafe fn word32_or(&self, left: SloppyTNode<Word32T>, right: SloppyTNode<Word32T>) -> TNode<Word32T> {
        self.add_node_as::<Word32T>(self.graph().new_node_sloppy_t_node(self.machine().word32_or(), left, right))
    }

    pub unsafe fn word32_sar(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word32_sar(), left, right))
    }

    pub unsafe fn word32_sar_shift_out_zeros(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word32_sar_shift_out_zeros(), left, right))
    }

    pub unsafe fn word32_shl(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word32_shl(), left, right))
    }

    pub unsafe fn word32_shr(&self, left: SloppyTNode<Word32T>, right: SloppyTNode<Word32T>) -> TNode<Word32T> {
        self.add_node_as::<Word32T>(self.graph().new_node_sloppy_t_node(self.machine().word32_shr(), left, right))
    }

    pub unsafe fn word32_xor(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word32_xor(), left, right))
    }

    pub unsafe fn word64_and(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_and(), left, right))
    }

    pub unsafe fn word64_equal(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_equal(), left, right))
    }

    pub unsafe fn word64_or(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_or(), left, right))
    }

    pub unsafe fn word64_sar(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_sar(), left, right))
    }

    pub unsafe fn word64_sar_shift_out_zeros(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_sar_shift_out_zeros(), left, right))
    }

    pub unsafe fn word64_shl(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_shl(), left, right))
    }

    pub unsafe fn word64_shr(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_shr(), left, right))
    }

    pub unsafe fn word64_xor(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word64_xor(), left, right))
    }

    pub unsafe fn word_and(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_and(), left, right))
    }

    pub unsafe fn word_equal(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_equal(), left, right))
    }

    pub unsafe fn word_or(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_or(), left, right))
    }

    pub unsafe fn word_sar(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_sar(ShiftKind::Normal), left, right))
    }

    pub unsafe fn word_sar_shift_out_zeros(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_sar_shift_out_zeros(), left, right))
    }

    pub unsafe fn word_shl(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_shl(), left, right))
    }

    pub unsafe fn word_shr(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_shr(), left, right))
    }

    pub unsafe fn word_xor(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.machine().word_xor(), left, right))
    }

    pub unsafe fn uint_ptr_less_than(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<BoolT> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.uint64_less_than(
                SloppyTNode::from_t_node(TNode::<Uint64T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::from_t_node(TNode::<Uint64T>::unchecked_cast(right.to_node_ptr())),
            )
        } else {
            self.uint32_less_than(
                SloppyTNode::from_t_node(TNode::<Uint32T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::from_t_node(TNode::<Uint32T>::unchecked_cast(right.to_node_ptr())),
            )
        }
    }

    pub unsafe fn uint_ptr_less_than_or_equal(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<BoolT> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.uint64_less_than_or_equal(
                SloppyTNode::from_t_node(TNode::<Uint64T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::from_t_node(TNode::<Uint64T>::unchecked_cast(right.to_node_ptr())),
            )
        } else {
            self.uint32_less_than_or_equal(
                SloppyTNode::from_t_node(TNode::<Uint32T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::from_t_node(TNode::<Uint32T>::unchecked_cast(right.to_node_ptr())),
            )
        }
    }

    pub unsafe fn uint_ptr_add(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(self.int64_add(left.to_node_ptr(), right.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(self.int32_add(left.to_node_ptr(), right.to_node_ptr()))
        }
    }

    pub unsafe fn uint_ptr_sub(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(self.int64_sub(left.to_node_ptr(), right.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(self.int32_sub(left.to_node_ptr(), right.to_node_ptr()))
        }
    }

    pub unsafe fn uint_ptr_div(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(self.uint64_div(left.to_node_ptr(), right.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(self.uint32_div(left.to_node_ptr(), right.to_node_ptr()))
        }
    }

    pub unsafe fn change_uint32_to_uint_ptr(&self, value: SloppyTNode<Uint32T>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(self.change_uint32_to_uint64(value.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(value.to_node_ptr())
        }
    }

    pub unsafe fn int32_add_with_overflow(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(
            self.machine().int32_add_with_overflow(),
            left,
            right,
            self.control(),
        ))
    }

    pub unsafe fn int32_div(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().int32_div(), left, right, self.control()))
    }

    pub unsafe fn int32_mod(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().int32_mod(), left, right, self.control()))
    }

    pub unsafe fn int32_mul_with_overflow(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(
            self.machine().int32_mul_with_overflow(),
            left,
            right,
            self.control(),
        ))
    }

    pub unsafe fn int32_sub_with_overflow(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(
            self.machine().int32_sub_with_overflow(),
            left,
            right,
            self.control(),
        ))
    }

    pub unsafe fn int64_add_with_overflow(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(
            self.machine().int64_add_with_overflow(),
            left,
            right,
            self.control(),
        ))
    }

    pub unsafe fn int64_div(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().int64_div(), left, right, self.control()))
    }

    pub unsafe fn int64_mod(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().int64_mod(), left, right, self.control()))
    }

    pub unsafe fn int64_mul_with_overflow(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(
            self.machine().int64_mul_with_overflow(),
            left,
            right,
            self.control(),
        ))
    }

    pub unsafe fn int64_sub_with_overflow(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(
            self.machine().int64_sub_with_overflow(),
            left,
            right,
            self.control(),
        ))
    }

    pub unsafe fn uint32_div(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().uint32_div(), left, right, self.control()))
    }

    pub unsafe fn uint32_mod(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().uint32_mod(), left, right, self.control()))
    }

    pub unsafe fn uint64_div(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().uint64_div(), left, right, self.control()))
    }

    pub unsafe fn uint64_mod(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_control_node(self.machine().uint64_mod(), left, right, self.control()))
    }

    pub unsafe fn int_ptr_equal(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> { self.word_equal(left, right) }

    pub unsafe fn tagged_equal(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.word32_equal(SloppyTNode::new(left), SloppyTNode::new(right)).to_node_ptr()
    }

    pub unsafe fn smi_sub(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.change_uint32_to_uint64(self.int32_sub(left, right))
    }

    pub unsafe fn smi_less_than(&self, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        self.int32_less_than(left, right)
    }

    pub unsafe fn float64_round_down(&self, value: Ptr<Node>) -> Ptr<Node> {
        check!(self.machine().float64_round_down().is_supported(), c"machine()->Float64RoundDown().IsSupported()");
        self.add_node(self.graph().new_node_with_node(self.machine().float64_round_down().op(), value))
    }

    pub unsafe fn float64_round_truncate(&self, value: Ptr<Node>) -> Ptr<Node> {
        check!(
            self.machine().float64_round_truncate().is_supported(),
            c"machine()->Float64RoundTruncate().IsSupported()"
        );
        self.add_node(self.graph().new_node_with_node(self.machine().float64_round_truncate().op(), value))
    }

    pub unsafe fn truncate_float64_to_int64(&self, value: Ptr<Node>, kind: TruncateKind) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().truncate_float64_to_int64(kind), value))
    }

    pub unsafe fn projection(&self, index: i32, value: Ptr<Node>, ctrl: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(
            self.common().projection(index as usize),
            value,
            if !ctrl.is_null() { ctrl } else { self.control().to_node_ptr() },
        ))
    }
}

impl JSGraphAssembler {
    pub unsafe fn allocate(&self, allocation: AllocationType, size: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified().allocate_raw(Type::any(), allocation),
            size,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_map(&self, object: TNode<HeapObject>) -> TNode<Map> {
        TNode::unchecked_cast(self.load_field_node(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            object.to_node_ptr(),
        ))
    }

    pub unsafe fn load_field_node(&self, access: Ptr<FieldAccess>, object: Ptr<Node>) -> Ptr<Node> {
        let value = self.add_node(self.graph().new_node_effect_node_control(
            self.simplified().load_field(access),
            object,
            self.effect(),
            self.control(),
        ));
        value
    }

    pub unsafe fn load_elements_kind(&self, map: TNode<Map>) -> TNode<Uint32T> {
        let bit_field2 = self.enter_machine_graph::<Uint8T, _>(
            self.load_field::<Uint8T>(Ptr::to(&mut AccessBuilder::for_map_bit_field2()), TNode::from_t_node_map(map)),
            UseInfo::truncating_word32(),
        );
        TNode::unchecked_cast(
            self.word32_shr(
                SloppyTNode::from_t_node(TNode::<Word32T>::unchecked_cast(bit_field2.to_node_ptr())),
                SloppyTNode::from_t_node_2(self.uint32_constant(BIT_FIELD_SHIFT_2 as u32)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn load_element_node(
        &self,
        access: Ptr<ElementAccess>,
        object: Ptr<Node>,
        index: Ptr<Node>,
    ) -> Ptr<Node> {
        let value = self.add_node(self.graph().new_node_node_effect(
            self.simplified().load_element(access),
            object,
            index,
            self.effect(),
            self.control(),
        ));
        value
    }

    pub unsafe fn store_field(&self, access: Ptr<FieldAccess>, object: Ptr<Node>, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified().store_field(access, true),
            object,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn clear_pending_message(&self) -> Ptr<Node> {
        let pending_message = self.isolate_field(IsolateFieldId::PendingMessage);
        self.add_node(self.graph().new_node_hole(
            self.simplified().store_message(),
            pending_message,
            self.jsgraph().the_hole_constant(),
            self.effect(),
            self.control(),
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn load_map(&self, object: Ptr<Node>) -> TNode<Map> {
        let map_word =
            self.load_i32(MachineType::TaggedPointer(), object, offset_of!(HeapObject, map) as i32 - HEAP_OBJECT_TAG);
        TNode::unchecked_cast(map_word)
    }
}

impl JSGraphAssembler {
    pub unsafe fn store_element(
        &self,
        access: Ptr<ElementAccess>,
        object: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.simplified().store_element(access),
            object,
            index,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn transition_and_store_element(
        &self,
        double_map: MapRef,
        fast_map: MapRef,
        object: TNode<HeapObject>,
        index: TNode<Number>,
        value: TNode<Object>,
    ) {
        self.add_node(self.graph().new_node_number(
            self.simplified().transition_and_store_element(double_map, fast_map),
            object,
            index,
            value,
            self.effect(),
            self.control(),
        ));
    }

    pub unsafe fn string_length(&self, string: TNode<String>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_operator_t_node(self.simplified().string_length(), string))
    }

    pub unsafe fn reference_equal(&self, lhs: TNode<Object>, rhs: TNode<Object>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(self.graph().new_node_t_node_operator(
            self.simplified().reference_equal(),
            lhs,
            rhs,
        ))
    }

    pub unsafe fn number_equal(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(self.graph().new_node_t_node_operator(self.simplified().number_equal(), lhs, rhs))
    }

    pub unsafe fn number_min(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(self.simplified().number_min(), lhs, rhs))
    }

    pub unsafe fn number_max(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(self.simplified().number_max(), lhs, rhs))
    }

    pub unsafe fn number_add(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(self.simplified().number_add(), lhs, rhs))
    }

    pub unsafe fn number_subtract(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(self.simplified().number_subtract(), lhs, rhs))
    }

    pub unsafe fn number_less_than(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(self.graph().new_node_t_node_operator(
            self.simplified().number_less_than(),
            lhs,
            rhs,
        ))
    }

    pub unsafe fn number_less_than_or_equal(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(self.graph().new_node_t_node_operator(
            self.simplified().number_less_than_or_equal(),
            lhs,
            rhs,
        ))
    }

    pub unsafe fn number_shift_right_logical(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(
            self.simplified().number_shift_right_logical(),
            lhs,
            rhs,
        ))
    }

    pub unsafe fn number_bitwise_and(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(
            self.simplified().number_bitwise_and(),
            lhs,
            rhs,
        ))
    }

    pub unsafe fn number_bitwise_or(&self, lhs: TNode<Number>, rhs: TNode<Number>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_operator(
            self.simplified().number_bitwise_or(),
            lhs,
            rhs,
        ))
    }

    pub unsafe fn string_substring(
        &self,
        string: TNode<String>,
        from: TNode<Number>,
        to: TNode<Number>,
    ) -> TNode<String> {
        self.add_node_as::<String>(self.graph().new_node_number(
            self.simplified().string_substring(),
            string,
            from,
            to,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn object_is_callable(&self, value: TNode<Object>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(
            self.graph().new_node_operator_t_node(self.simplified().object_is_callable(), value),
        )
    }

    pub unsafe fn object_is_smi(&self, value: TNode<Object>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(self.graph().new_node_operator_t_node(self.simplified().object_is_smi(), value))
    }

    pub unsafe fn object_is_undetectable(&self, value: TNode<Object>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(
            self.graph().new_node_operator_t_node(self.simplified().object_is_undetectable(), value),
        )
    }

    pub unsafe fn boolean_not(&self, cond: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.simplified().boolean_not(), cond))
    }

    pub unsafe fn check_smi(&self, value: Ptr<Node>, feedback: Ptr<FeedbackSource>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified().check_smi(feedback),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_number_fits_int32(&self, value: Ptr<Node>, feedback: Ptr<FeedbackSource>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified().check_number_fits_int32(feedback),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_number(&self, value: Ptr<Node>, feedback: Ptr<FeedbackSource>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified().check_number(feedback),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_if(
        &self,
        cond: Ptr<Node>,
        reason: DeoptimizeReason,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified().check_if(reason, feedback),
            cond,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn assert(&self, cond: Ptr<Node>, condition_string: Ptr<i8>, file: Ptr<i8>, line: i32) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.common().assert(BranchSemantics::JS, condition_string, file, line),
            cond,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn assert_word32_t(&self, cond: TNode<Word32T>, condition_string: Ptr<i8>, file: Ptr<i8>, line: i32) {
        self.add_node(self.graph().new_node_effect_t_node_control(
            self.common().assert(BranchSemantics::Machine, condition_string, file, line),
            cond,
            self.effect(),
            self.control(),
        ));
    }

    pub unsafe fn detach_context_cell(
        &self,
        context: TNode<Object>,
        new_value: TNode<Object>,
        index: i32,
        frame_state: FrameState,
    ) {
        self.add_node_as::<Object>(self.graph().new_node_t_node_object(
            self.javascript().detach_context_cell(index),
            context,
            new_value,
            self.no_context_constant(),
            frame_state.to_node_ptr(),
            self.effect(),
            self.control(),
        ));
    }

    pub unsafe fn number_is_float64_hole(&self, value: TNode<Number>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(
            self.graph().new_node_operator_t_node(self.simplified().number_is_float64_hole(), value),
        )
    }

    pub unsafe fn to_boolean(&self, value: TNode<Object>) -> TNode<Boolean> {
        self.add_node_as::<Boolean>(self.graph().new_node_operator_t_node(self.simplified().to_boolean(), value))
    }

    pub unsafe fn convert_tagged_hole_to_undefined(&self, value: TNode<Object>) -> TNode<Object> {
        self.add_node_as::<Object>(
            self.graph().new_node_operator_t_node(self.simplified().convert_tagged_hole_to_undefined(), value),
        )
    }

    pub unsafe fn maybe_grow_fast_elements(
        &self,
        kind: ElementsKind,
        feedback: Ptr<FeedbackSource>,
        array: TNode<JSArray>,
        elements: TNode<FixedArrayBase>,
        index_needed: TNode<Number>,
        old_length: TNode<Number>,
    ) -> TNode<FixedArrayBase> {
        let mode: GrowFastElementsMode = if is_double_elements_kind(kind) {
            GrowFastElementsMode::DoubleElements
        } else {
            GrowFastElementsMode::SmiOrObjectElements
        };
        self.add_node_as::<FixedArrayBase>(self.graph().new_node_fixed_array_base(
            self.simplified().maybe_grow_fast_elements(mode, feedback),
            array,
            elements,
            index_needed,
            old_length,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn double_array_max(&self, array: TNode<JSArray>) -> TNode<Object> {
        self.add_node_as::<Object>(self.graph().new_node_effect_t_node_control(
            self.simplified().double_array_max(),
            array,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn double_array_min(&self, array: TNode<JSArray>) -> TNode<Object> {
        self.add_node_as::<Object>(self.graph().new_node_effect_t_node_control(
            self.simplified().double_array_min(),
            array,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn string_char_code_at(&self, string: TNode<String>, position: TNode<Number>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_t_node_effect(
            self.simplified().string_char_code_at(),
            string,
            position,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn string_from_single_char_code(&self, code: TNode<Number>) -> TNode<String> {
        self.add_node_as::<String>(
            self.graph().new_node_operator_t_node(self.simplified().string_from_single_char_code(), code),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder {
    pub assembler: Ptr<JSGraphAssembler>,
    pub instance_type: InstanceType,
    pub candidates: SetElementsKind,
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.candidates.destroy_2(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        assembler: Ptr<JSGraphAssembler>,
        instance_type: InstanceType,
        candidates: Ptr<SetElementsKind>,
    ) {
        self.m().assembler = assembler;
        self.m().instance_type = instance_type;
        self.candidates.construct_move(candidates);
        rt::dcheck!(!self.assembler.is_null());
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        rt::dcheck!(
            self.instance_type == instance_types::JS_DATA_VIEW_TYPE
                || self.instance_type == instance_types::JS_TYPED_ARRAY_TYPE
        );
    }

    #[inline]
    pub unsafe fn maybe_rab_gsab(&self) -> bool {
        if self.candidates.empty() {
            return true;
        }
        !all_of_container(self.candidates.p(), Ptr::to(&mut MaybeRabGsabClosure { _empty: 0 }))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRabGsabClosure {
    pub _empty: u8,
}

impl MaybeRabGsabClosure {
    #[inline]
    pub unsafe fn call(&self, e: ElementsKind) -> bool { !is_rab_gsab_typed_array_elements_kind(e) }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn try_compute_static_element_shift(&self) -> optional_2<i32> {
        rt::dcheck!(self.instance_type != instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE);
        if self.instance_type == instance_types::JS_DATA_VIEW_TYPE {
            return optional_2::from_value(0);
        }
        if self.candidates.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let shift = elements_kind_to_shift_size(*self.candidates.begin_mut_2().deref());
        if !all_of_container(self.candidates.p(), Ptr::to(&mut TryComputeStaticElementShiftClosure { shift })) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(shift)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryComputeStaticElementShiftClosure {
    pub shift: i32,
}

impl TryComputeStaticElementShiftClosure {
    #[inline]
    pub unsafe fn call(&self, e: ElementsKind) -> bool { elements_kind_to_shift_size(e) == self.shift }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn try_compute_static_element_size(&self) -> optional_2<i32> {
        rt::dcheck!(self.instance_type != instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE);
        if self.instance_type == instance_types::JS_DATA_VIEW_TYPE {
            return optional_2::from_value(1);
        }
        if self.candidates.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let size = elements_kind_to_byte_size(*self.candidates.begin_mut_2().deref());
        if !all_of_container(self.candidates.p(), Ptr::to(&mut TryComputeStaticElementSizeClosure { size })) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryComputeStaticElementSizeClosure {
    pub size: i32,
}

impl TryComputeStaticElementSizeClosure {
    #[inline]
    pub unsafe fn call(&self, e: ElementsKind) -> bool { elements_kind_to_byte_size(e) == self.size }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_length(&self, mut view: TNode<JSArrayBufferView>, context: TNode<Context>) -> TNode<UintPtrT> {
        let a = self.assembler;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let gsab_fixed_or_normal = {
            let view = view.p();
            move || -> TNode<UintPtrT> {
                let byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let size_opt = self.try_compute_static_element_size();
                if size_opt.to_bool() {
                    a.uint_ptr_div(byte_length, a.uint_ptr_constant(*size_opt.deref_mut() as usize))
                } else {
                    let typed_array_map = a.load_field::<Map>(
                        Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::NoWriteBarrier, SharedFlag::new(false))),
                        TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    );
                    let elements_kind = a.load_elements_kind(typed_array_map);
                    let mut element_size = a.lookup_byte_size_for_elements_kind(elements_kind);
                    a.uint_ptr_div(byte_length, a.change_uint32_to_uint_ptr(SloppyTNode::from_t_node(element_size)))
                }
            }
        };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // load from the view.
        if !self.maybe_rab_gsab() {
            return gsab_fixed_or_normal();
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = a.enter_machine_graph::<Word32T, _>(
            a.load_field::<Word32T>(
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_bit_field()),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = a.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(a.uint32_constant(JSArrayBufferViewFlag::IsLengthTracking as u32)),
        );
        let backed_by_rab_bit = a.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(a.uint32_constant(JSArrayBufferViewFlag::IsBackedByRab as u32)),
        );
        // Load the underlying buffer.
        let mut buffer = a.load_field::<HeapObject>(
            Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer()),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Compute the element size.
        let size_opt = self.try_compute_static_element_size();
        let mut element_size: TNode<Uint32T> = if size_opt.to_bool() {
            a.uint32_constant(*size_opt.deref_mut() as u32)
        } else {
            rt::dcheck!(self.instance_type == instance_types::JS_TYPED_ARRAY_TYPE);
            let typed_array_map = a.load_field::<Map>(
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::NoWriteBarrier, SharedFlag::new(false))),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            );
            let elements_kind = a.load_elements_kind(typed_array_map);
            a.lookup_byte_size_for_elements_kind(elements_kind)
        };
        // 2) Fixed length backed by RAB (can go oob once constructed)
        let rab_fixed = {
            let view = view.p();
            let buffer = buffer.p();
            let element_size = element_size.p();
            move || -> TNode<UintPtrT> {
                let unchecked_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let underlying_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_byte_length()),
                    *buffer,
                    Ptr::to(&mut UseInfo::word()),
                );
                let byte_offset = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let byte_length: TNode<UintPtrT> = {
                    rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(TNode::<Word32T>::from_t_node(a.uint_ptr_less_than_or_equal(a.uint_ptr_add(byte_offset, unchecked_byte_length), underlying_byte_length))));
                    rt::temp!(t_2, function_3<TNode<UintPtrT>>);
                    rt::temp!(t_3, function_3<TNode<UintPtrT>>);
                    t.then({
                        *t_2.p().m() = rt::function!(move || unchecked_byte_length);
                        t_2.live()
                    })
                    .else_({
                        *t_3.p().m() = rt::function!(move || a.uint_ptr_constant(0));
                        t_3.live()
                    })
                    .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
                };
                a.uint_ptr_div(byte_length, a.change_uint32_to_uint_ptr(SloppyTNode::from_t_node(*element_size)))
            }
        };
        // 3) Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let rab_tracking = {
            let buffer = buffer.p();
            let view = view.p();
            let element_size = element_size.p();
            move || -> TNode<UintPtrT> {
                let byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_byte_length()),
                    *buffer,
                    Ptr::to(&mut UseInfo::word()),
                );
                let byte_offset = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(a.word32_and(SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_length, a.uint_ptr_constant(JSArrayBuffer::MAX_BYTE_LENGTH))), SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_offset, byte_length)))));
                rt::temp!(t_2, function_3<TNode<UintPtrT>>);
                rt::temp!(t_3, function_3<TNode<UintPtrT>>);
                t.then({
                    *t_2.p().m() = rt::function!(move || -> TNode<UintPtrT> {
                        // length = floor((byte_length - byte_offset) / element_size)
                        a.uint_ptr_div(
                            a.uint_ptr_sub(byte_length, byte_offset),
                            a.change_uint32_to_uint_ptr(SloppyTNode::from_t_node(*element_size)),
                        )
                    });
                    t_2.live()
                })
                .else_({
                    *t_3.p().m() = rt::function!(move || a.uint_ptr_constant(0));
                    t_3.live()
                })
                .expect_true()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            }
        };
        // 4) Length-tracking backed by GSAB (BackingStore stores the length)
        let buffer = buffer.p();
        let view = view.p();
        let element_size = element_size.p();
        let gsab_tracking = move || -> TNode<UintPtrT> {
            let temp = TNode::<Number>::unchecked_cast(
                a.type_guard::<Object>(
                    TypeCache::get().js_array_buffer_view_byte_length_type,
                    a.js_call_runtime1(
                        FunctionId::GrowableSharedArrayBufferByteLength,
                        TNode::from_t_node_heap_object(*buffer),
                        context,
                        optional_3::from_nullopt_t(NULLOPT),
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
                    ),
                )
                .to_node_ptr(),
            );
            let byte_length = a.enter_machine_graph::<UintPtrT, _>(temp, UseInfo::word());
            let byte_offset = self.machine_load_field(
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                Ptr::to(&mut UseInfo::word()),
            );
            rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(a.word32_and(SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_length, a.uint_ptr_constant(JSArrayBuffer::MAX_BYTE_LENGTH))), SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_offset, byte_length)))));
            rt::temp!(t_2, function_3<TNode<UintPtrT>>);
            rt::temp!(t_3, function_3<TNode<UintPtrT>>);
            t.then({
                *t_2.p().m() = rt::function!(move || -> TNode<UintPtrT> {
                    // length = floor((byte_length - byte_offset) / element_size)
                    a.uint_ptr_div(
                        a.uint_ptr_sub(byte_length, byte_offset),
                        a.change_uint32_to_uint_ptr(SloppyTNode::from_t_node(*element_size)),
                    )
                });
                t_2.live()
            })
            .else_({
                *t_3.p().m() = rt::function!(move || a.uint_ptr_constant(0));
                t_3.live()
            })
            .expect_true()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
        };
        rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(length_tracking_bit));
        rt::temp!(t_2, function_3<TNode<UintPtrT>>);
        rt::temp!(t_3, function_3<TNode<UintPtrT>>);
        t.then({
            *t_2.p().m() = rt::function!(move || -> TNode<UintPtrT> {
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t_4 = a.machine_select_if::<UintPtrT>(backed_by_rab_bit));
                rt::temp!(t_5, function_3<TNode<UintPtrT>>);
                rt::temp!(t_6, function_3<TNode<UintPtrT>>);
                t_4.then({
                    *t_5.p().m() = rt::function!(rab_tracking());
                    t_5.live()
                })
                .else_({
                    *t_6.p().m() = rt::function!(gsab_tracking());
                    t_6.live()
                })
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            });
            t_2.live()
        })
        .else_({
            *t_3.p().m() = rt::function!(move || -> TNode<UintPtrT> {
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t_4 = a.machine_select_if::<UintPtrT>(backed_by_rab_bit));
                rt::temp!(t_5, function_3<TNode<UintPtrT>>);
                rt::temp!(t_6, function_3<TNode<UintPtrT>>);
                t_4.then({
                    *t_5.p().m() = rt::function!(rab_fixed());
                    t_5.live()
                })
                .else_({
                    *t_6.p().m() = rt::function!(gsab_fixed_or_normal());
                    t_6.live()
                })
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            });
            t_3.live()
        })
        .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
    }

    #[inline]
    pub unsafe fn build_byte_length(
        &self,
        mut view: TNode<JSArrayBufferView>,
        context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = self.assembler;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let gsab_fixed_or_normal = {
            let view = view.p();
            move || {
                self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                )
            }
        };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // use load from the view.
        if !self.maybe_rab_gsab() {
            return gsab_fixed_or_normal();
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = a.enter_machine_graph::<Word32T, _>(
            a.load_field::<Word32T>(
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_bit_field()),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = a.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(a.uint32_constant(JSArrayBufferViewFlag::IsLengthTracking as u32)),
        );
        let backed_by_rab_bit = a.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(a.uint32_constant(JSArrayBufferViewFlag::IsBackedByRab as u32)),
        );
        // Load the underlying buffer.
        let mut buffer = a.load_field::<HeapObject>(
            Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer()),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Case 2: Fixed length backed by RAB (can go oob once constructed)
        let rab_fixed = {
            let view = view.p();
            let buffer = buffer.p();
            move || -> TNode<UintPtrT> {
                let unchecked_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let underlying_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_byte_length()),
                    *buffer,
                    Ptr::to(&mut UseInfo::word()),
                );
                let byte_offset = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(TNode::<Word32T>::from_t_node(a.uint_ptr_less_than_or_equal(a.uint_ptr_add(byte_offset, unchecked_byte_length), underlying_byte_length))));
                rt::temp!(t_2, function_3<TNode<UintPtrT>>);
                rt::temp!(t_3, function_3<TNode<UintPtrT>>);
                t.then({
                    *t_2.p().m() = rt::function!(move || unchecked_byte_length);
                    t_2.live()
                })
                .else_({
                    *t_3.p().m() = rt::function!(move || a.uint_ptr_constant(0));
                    t_3.live()
                })
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            }
        };
        let round_down_to_element_size = {
            let view = view.p();
            move |byte_size: TNode<UintPtrT>| -> TNode<UintPtrT> {
                let shift_opt = self.try_compute_static_element_shift();
                if shift_opt.to_bool() {
                    let all_bits: usize = usize::MAX;
                    if *shift_opt.deref_mut() == 0 {
                        return byte_size;
                    }
                    return TNode::unchecked_cast(a.word_and(
                        byte_size.to_node_ptr(),
                        a.uint_ptr_constant(all_bits.wrapping_shl(*shift_opt.deref_mut() as u32)).to_node_ptr(),
                    ));
                }
                rt::dcheck!(self.instance_type == instance_types::JS_TYPED_ARRAY_TYPE);
                let typed_array_map = a.load_field::<Map>(
                    Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::NoWriteBarrier, SharedFlag::new(false))),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                );
                let elements_kind = a.load_elements_kind(typed_array_map);
                let element_shift = a.lookup_byte_shift_for_elements_kind(elements_kind);
                TNode::<UintPtrT>::unchecked_cast(a.word_shl(
                    a.word_shr(byte_size.to_node_ptr(), element_shift.to_node_ptr()),
                    element_shift.to_node_ptr(),
                ))
            }
        };
        // Case 3: Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let rab_tracking = {
            let buffer = buffer.p();
            let view = view.p();
            move || -> TNode<UintPtrT> {
                let byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_byte_length()),
                    *buffer,
                    Ptr::to(&mut UseInfo::word()),
                );
                let byte_offset = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(a.word32_and(SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_length, a.uint_ptr_constant(JSArrayBuffer::MAX_BYTE_LENGTH))), SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_offset, byte_length)))));
                rt::temp!(t_2, function_3<TNode<UintPtrT>>);
                rt::temp!(t_3, function_3<TNode<UintPtrT>>);
                t.then({
                    *t_2.p().m() =
                        rt::function!(move || round_down_to_element_size(a.uint_ptr_sub(byte_length, byte_offset)));
                    t_2.live()
                })
                .else_({
                    *t_3.p().m() = rt::function!(move || a.uint_ptr_constant(0));
                    t_3.live()
                })
                .expect_true()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            }
        };
        // Case 4: Length-tracking backed by GSAB (BackingStore stores the length)
        let buffer = buffer.p();
        let view = view.p();
        let gsab_tracking = move || -> TNode<UintPtrT> {
            let temp = TNode::<Number>::unchecked_cast(
                a.type_guard::<Object>(
                    TypeCache::get().js_array_buffer_view_byte_length_type,
                    a.js_call_runtime1(
                        FunctionId::GrowableSharedArrayBufferByteLength,
                        TNode::from_t_node_heap_object(*buffer),
                        context,
                        optional_3::from_nullopt_t(NULLOPT),
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
                    ),
                )
                .to_node_ptr(),
            );
            let byte_length = a.enter_machine_graph::<UintPtrT, _>(temp, UseInfo::word());
            let byte_offset = self.machine_load_field(
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                Ptr::to(&mut UseInfo::word()),
            );
            rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(a.word32_and(SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_length, a.uint_ptr_constant(JSArrayBuffer::MAX_BYTE_LENGTH))), SloppyTNode::from_t_node_2(a.uint_ptr_less_than_or_equal(byte_offset, byte_length)))));
            rt::temp!(t_2, function_3<TNode<UintPtrT>>);
            rt::temp!(t_3, function_3<TNode<UintPtrT>>);
            t.then({
                *t_2.p().m() =
                    rt::function!(move || round_down_to_element_size(a.uint_ptr_sub(byte_length, byte_offset)));
                t_2.live()
            })
            .else_({
                *t_3.p().m() = rt::function!(move || a.uint_ptr_constant(0));
                t_3.live()
            })
            .expect_true()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
        };
        rt::object!(IfBuilder1<UintPtrT, Word32T>, t = a.machine_select_if::<UintPtrT>(length_tracking_bit));
        rt::temp!(t_2, function_3<TNode<UintPtrT>>);
        rt::temp!(t_3, function_3<TNode<UintPtrT>>);
        t.then({
            *t_2.p().m() = rt::function!(move || -> TNode<UintPtrT> {
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t_4 = a.machine_select_if::<UintPtrT>(backed_by_rab_bit));
                rt::temp!(t_5, function_3<TNode<UintPtrT>>);
                rt::temp!(t_6, function_3<TNode<UintPtrT>>);
                t_4.then({
                    *t_5.p().m() = rt::function!(rab_tracking());
                    t_5.live()
                })
                .else_({
                    *t_6.p().m() = rt::function!(gsab_tracking());
                    t_6.live()
                })
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            });
            t_2.live()
        })
        .else_({
            *t_3.p().m() = rt::function!(move || -> TNode<UintPtrT> {
                rt::object!(IfBuilder1<UintPtrT, Word32T>, t_4 = a.machine_select_if::<UintPtrT>(backed_by_rab_bit));
                rt::temp!(t_5, function_3<TNode<UintPtrT>>);
                rt::temp!(t_6, function_3<TNode<UintPtrT>>);
                t_4.then({
                    *t_5.p().m() = rt::function!(rab_fixed());
                    t_5.live()
                })
                .else_({
                    *t_6.p().m() = rt::function!(gsab_fixed_or_normal());
                    t_6.live()
                })
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
            });
            t_3.live()
        })
        .value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>()
    }

    #[inline]
    pub unsafe fn build_detached_or_out_of_bounds_check(&self, mut view: TNode<JSArrayBufferView>) -> TNode<Word32T> {
        let a = self.assembler;
        // Load the underlying buffer and its bitfield.
        let buffer = a.load_field::<HeapObject>(
            Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer()),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Mask the detached bit.
        let mut detached_bit = a.array_buffer_detached_bit(buffer);
        // If we statically know we cannot have rab/gsab backed, we are done here.
        if !self.maybe_rab_gsab() {
            return detached_bit;
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = a.enter_machine_graph::<Word32T, _>(
            a.load_field::<Word32T>(
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_bit_field()),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = a.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(a.uint32_constant(JSArrayBufferViewFlag::IsLengthTracking as u32)),
        );
        let backed_by_rab_bit = a.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(a.uint32_constant(JSArrayBufferViewFlag::IsBackedByRab as u32)),
        );
        let rab_length_tracking = {
            let view = view.p();
            let detached_bit = detached_bit.p();
            move || -> TNode<Word32T> {
                let byte_offset = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let underlying_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_byte_length()),
                    buffer,
                    Ptr::to(&mut UseInfo::word()),
                );
                a.word32_or(
                    SloppyTNode::from_t_node(*detached_bit),
                    SloppyTNode::from_t_node_2(a.uint_ptr_less_than(underlying_byte_length, byte_offset)),
                )
            }
        };
        let rab_fixed = {
            let view = view.p();
            let detached_bit = detached_bit.p();
            move || -> TNode<Word32T> {
                let unchecked_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let byte_offset = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                    TNode::<HeapObject>::from_t_node_js_array_buffer_view(*view),
                    Ptr::to(&mut UseInfo::word()),
                );
                let underlying_byte_length = self.machine_load_field(
                    Ptr::to(&mut AccessBuilder::for_js_array_buffer_byte_length()),
                    buffer,
                    Ptr::to(&mut UseInfo::word()),
                );
                a.word32_or(
                    SloppyTNode::from_t_node(*detached_bit),
                    SloppyTNode::from_t_node_2(a.uint_ptr_less_than(
                        underlying_byte_length,
                        a.uint_ptr_add(byte_offset, unchecked_byte_length),
                    )),
                )
            }
        };
        // Dispatch depending on rab/gsab and length tracking.
        rt::object!(IfBuilder1<Word32T, Word32T>, t = a.machine_select_if::<Word32T>(backed_by_rab_bit));
        rt::temp!(t_5, function_3<TNode<Word32T>>);
        rt::temp!(t_6, function_3<TNode<Word32T>>);
        t.then({
            *t_5.p().m() = rt::function!(move || -> TNode<Word32T> {
                rt::object!(IfBuilder1<Word32T, Word32T>, t_2 = a.machine_select_if::<Word32T>(length_tracking_bit));
                rt::temp!(t_3, function_3<TNode<Word32T>>);
                rt::temp!(t_4, function_3<TNode<Word32T>>);
                t_2.then({
                    *t_3.p().m() = rt::function!(rab_length_tracking());
                    t_3.live()
                })
                .else_({
                    *t_4.p().m() = rt::function!(rab_fixed());
                    t_4.live()
                })
                .value::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>()
            });
            t_5.live()
        })
        .else_({
            let detached_bit = detached_bit.p();
            *t_6.p().m() = rt::function!(move || *detached_bit);
            t_6.live()
        })
        .value::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>()
    }

    #[inline]
    pub unsafe fn machine_load_field(
        &self,
        access: Ptr<FieldAccess>,
        object: TNode<HeapObject>,
        use_info: Ptr<UseInfo>,
    ) -> TNode<UintPtrT> {
        self.assembler
            .enter_machine_graph::<UintPtrT, _>(self.assembler.load_field::<UintPtrT>(access, object), *use_info)
    }
}

impl rt::Destroy for ArrayBufferViewAccessBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBufferViewAccessBuilder) { ArrayBufferViewAccessBuilder::destroy(&*this) }
}

impl JSGraphAssembler {
    /// Computes the byte length for a given {array_buffer_view}. If the set of
    /// possible ElementsKinds is known statically pass as
    /// {elements_kinds_candidates} to allow the assembler to generate more
    /// efficient code. Pass an empty {elements_kinds_candidates} to generate code
    /// that is generic enough to handle all ElementsKinds.
    pub unsafe fn array_buffer_view_byte_length(
        &self,
        array_buffer_view: TNode<JSArrayBufferView>,
        instance_type: InstanceType,
        elements_kinds_candidates: Ptr<SetElementsKind>,
        context: TNode<Context>,
    ) -> TNode<Number> {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::object!(t = SetElementsKind::construct_move(elements_kinds_candidates));
            builder.construct(self.p(), instance_type, t);
        }
        let _builder = rt::guard(builder);
        self.exit_machine_graph::<Number, _>(
            builder.build_byte_length(array_buffer_view, context),
            MachineType::PointerRepresentation(),
            TypeCache::get().js_array_buffer_byte_length_type,
        )
    }

    /// Load just the detached bit on a TypedArray or DataView. For the full
    /// detached and out-of-bounds check on TypedArrays, please use
    /// check_if_typed_array_was_detached_or_out_of_bounds.
    pub unsafe fn array_buffer_detached_bit(&self, buffer: TNode<HeapObject>) -> TNode<Word32T> {
        let bitfield = self.enter_machine_graph::<Word32T, _>(
            self.load_field::<Word32T>(Ptr::to(&mut AccessBuilder::for_js_array_buffer_bit_field()), buffer),
            UseInfo::truncating_word32(),
        );
        self.word32_and(
            SloppyTNode::from_t_node(bitfield),
            SloppyTNode::from_t_node_2(self.uint32_constant(<BitField<bool, 2, 1>>::MASK_BOOL)),
        )
    }

    pub unsafe fn array_buffer_view_detached_bit(&self, array_buffer_view: TNode<JSArrayBufferView>) -> TNode<Word32T> {
        let buffer = self.load_field::<HeapObject>(
            Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer()),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(array_buffer_view),
        );
        self.array_buffer_detached_bit(buffer)
    }

    /// Computes the length for a given {typed_array}. If the set of possible
    /// ElementsKinds is known statically pass as {elements_kinds_candidates} to
    /// allow the assembler to generate more efficient code. Pass an empty
    /// {elements_kinds_candidates} to generate code that is generic enough to
    /// handle all ElementsKinds.
    pub unsafe fn typed_array_length(
        &self,
        typed_array: TNode<JSTypedArray>,
        elements_kinds_candidates: Ptr<SetElementsKind>,
        context: TNode<Context>,
    ) -> TNode<Number> {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::object!(t = SetElementsKind::construct_move(elements_kinds_candidates));
            builder.construct(self.p(), instance_types::JS_TYPED_ARRAY_TYPE, t);
        }
        let _builder = rt::guard(builder);
        self.exit_machine_graph::<Number, _>(
            builder.build_length(TNode::from_t_node_js_typed_array(typed_array), context),
            MachineType::PointerRepresentation(),
            TypeCache::get().js_typed_array_length_type,
        )
    }

    /// Performs the full detached check. This includes fixed-length RABs whos
    /// underlying buffer has been shrunk OOB.
    pub unsafe fn check_if_typed_array_was_detached_or_out_of_bounds(
        &self,
        typed_array: TNode<JSTypedArray>,
        elements_kinds_candidates: Ptr<SetElementsKind>,
        feedback: Ptr<FeedbackSource>,
    ) {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::object!(t = SetElementsKind::construct_move(elements_kinds_candidates));
            builder.construct(self.p(), instance_types::JS_TYPED_ARRAY_TYPE, t);
        }
        let _builder = rt::guard(builder);
        let detached_check =
            builder.build_detached_or_out_of_bounds_check(TNode::from_t_node_js_typed_array(typed_array));
        let is_not_detached = self.exit_machine_graph::<Boolean, _>(
            self.word32_equal(
                SloppyTNode::from_t_node(detached_check),
                SloppyTNode::from_t_node_2(self.uint32_constant(0)),
            ),
            MachineRepresentation::Bit,
            Type::boolean(),
        );
        self.check_if(is_not_detached.to_node_ptr(), DeoptimizeReason::ArrayBufferWasDetached, feedback);
    }

    pub unsafe fn lookup_byte_shift_for_elements_kind(&self, elements_kind: TNode<Uint32T>) -> TNode<Uint32T> {
        let mut index = self.change_uint32_to_uint_ptr(SloppyTNode::new(self.int32_sub(
            elements_kind.to_node_ptr(),
            self.uint32_constant(ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u32).to_node_ptr(),
        )));
        // Make sure we don't read out of bounds in case the elements_kind value is
        // not trusted.
        let table_size: usize = 32;
        index = TNode::<UintPtrT>::unchecked_cast(
            self.word_and(index.to_node_ptr(), self.uint_ptr_constant(table_size - 1).to_node_ptr()),
        );
        let shift_table = TNode::<RawPtrT>::unchecked_cast(
            self.external_constant(ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_shifts()),
        );
        TNode::from_t_node_uint8_t(TNode::unchecked_cast(self.load(
            MachineType::Uint8(),
            shift_table.to_node_ptr(),
            index.to_node_ptr(),
        )))
    }

    pub unsafe fn lookup_byte_size_for_elements_kind(&self, elements_kind: TNode<Uint32T>) -> TNode<Uint32T> {
        let mut index = self.change_uint32_to_uint_ptr(SloppyTNode::new(self.int32_sub(
            elements_kind.to_node_ptr(),
            self.uint32_constant(ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u32).to_node_ptr(),
        )));
        // Make sure we don't read out of bounds in case the elements_kind value is
        // not trusted.
        let table_size: usize = 32;
        index = TNode::<UintPtrT>::unchecked_cast(
            self.word_and(index.to_node_ptr(), self.uint_ptr_constant(table_size - 1).to_node_ptr()),
        );
        let size_table = TNode::<RawPtrT>::unchecked_cast(
            self.external_constant(ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_sizes()),
        );
        TNode::from_t_node_uint8_t(TNode::unchecked_cast(self.load(
            MachineType::Uint8(),
            size_table.to_node_ptr(),
            index.to_node_ptr(),
        )))
    }

    pub unsafe fn js_call_runtime1(
        &self,
        function_id: FunctionId,
        arg0: TNode<Object>,
        context: TNode<Context>,
        mut frame_state: optional_3<FrameState>,
        properties: Flags<OperatorProperty, u8>,
    ) -> TNode<Object> {
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let frame_state = frame_state.p();
                move || {
                    if frame_state.base.has_value() {
                        self.add_node_as::<Object>(self.graph().new_node_context(
                            self.javascript().call_runtime_with_arity(function_id, 1, properties),
                            arg0,
                            context,
                            (*frame_state).deref_mut_2().to_node_ptr(),
                            self.effect(),
                            self.control(),
                        ))
                    } else {
                        self.add_node_as::<Object>(self.graph().new_node_t_node_effect(
                            self.javascript().call_runtime_with_arity(function_id, 1, properties),
                            arg0,
                            context,
                            self.effect(),
                            self.control(),
                        ))
                    }
                }
            }))
            .0,
        ))
    }

    pub unsafe fn js_call_runtime2(
        &self,
        function_id: FunctionId,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        context: TNode<Context>,
        frame_state: FrameState,
    ) -> TNode<Object> {
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self.add_node_as::<Object>(
                self.graph().new_node_object_frame_state(
                    self.javascript().call_runtime_with_arity(
                        function_id,
                        2,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties)
                    ),
                    arg0,
                    arg1,
                    context,
                    frame_state,
                    self.effect(),
                    self.control()
                )
            )))
            .0,
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn type_guard_node(&self, type_: Type, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.common().type_guard(type_),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn checkpoint(&self, frame_state: FrameState) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_frame_state(
            self.common().checkpoint(),
            frame_state,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn debug_break(&self) -> Ptr<Node> {
        self.add_node(self.graph().new_node_control_effect(self.machine().debug_break(), self.effect(), self.control()))
    }

    pub unsafe fn unreachable(&self) -> Ptr<Node> {
        let result = self.unreachable_without_connect_to_end();
        self.connect_unreachable_to_end();
        self.initialize_effect_control(Ptr::null(), Ptr::null());
        result
    }

    /// This special variant doesn't connect the Unreachable node to end, and does
    /// not reset current effect/control. Intended only for special use-cases like
    /// lowering DeadValue.
    pub unsafe fn unreachable_without_connect_to_end(&self) -> Ptr<Node> {
        self.add_node(self.graph().new_node_control_effect(self.common().unreachable(), self.effect(), self.control()))
    }

    pub unsafe fn stack_slot(&self, size: i32, alignment: i32, is_tagged: bool) -> TNode<RawPtrT> {
        self.add_node_as::<RawPtrT>(self.graph().new_node_2(self.machine().stack_slot_i32(size, alignment, is_tagged)))
    }

    pub unsafe fn adapt_local_argument(&self, argument: Ptr<Node>) -> Ptr<Node> {
        // With indirect locals, the argument has to be stored on the stack and the
        // slot address is passed.
        let stack_slot = self.stack_slot(size_of::<usize>() as i32, align_of::<usize>() as i32, true).to_node_ptr();
        self.store_i32(
            StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
            stack_slot,
            0,
            self.bitcast_tagged_to_word(argument),
        );
        stack_slot
    }

    pub unsafe fn store(
        &self,
        rep: StoreRepresentation,
        object: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.machine().store(rep),
            object,
            offset,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn store_i32(
        &self,
        rep: StoreRepresentation,
        object: Ptr<Node>,
        offset: i32,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.store(rep, object, self.int_ptr_constant(offset as isize), value)
    }

    pub unsafe fn load(&self, type_: MachineType, object: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.machine().load(type_),
            object,
            offset,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_i32(&self, type_: MachineType, object: Ptr<Node>, offset: i32) -> Ptr<Node> {
        self.load(type_, object, self.int_ptr_constant(offset as isize))
    }

    pub unsafe fn store_unaligned(
        &self,
        rep: MachineRepresentation,
        object: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        let op: Ptr<Operator> =
            if matches!(rep, MachineRepresentation::Word8) || self.machine().unaligned_store_supported(rep) {
                self.machine().store(StoreRepresentation::new(rep, WriteBarrierKind::NoWriteBarrier))
            } else {
                self.machine().unaligned_store(rep)
            };
        self.add_node(self.graph().new_node_node_node_effect_2(
            op,
            object,
            offset,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_unaligned(&self, type_: MachineType, object: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        let op: Ptr<Operator> = if matches!(type_.representation(), MachineRepresentation::Word8)
            || self.machine().unaligned_load_supported(type_.representation())
        {
            self.machine().load(type_)
        } else {
            self.machine().unaligned_load(type_)
        };
        self.add_node(self.graph().new_node_node_effect(op, object, offset, self.effect(), self.control()))
    }

    pub unsafe fn trapping_store(
        &self,
        rep: MachineRepresentation,
        object: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.machine().trapping_store(rep),
            object,
            offset,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn trapping_load(&self, type_: MachineType, object: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.machine().trapping_load(type_),
            object,
            offset,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_trap_on_null(&self, type_: MachineType, object: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.machine().load_trap_on_null(type_),
            object,
            offset,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn store_trap_on_null(
        &self,
        rep: StoreRepresentation,
        object: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.machine().store_trap_on_null(rep),
            object,
            offset,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn retain(&self, buffer: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_operator(self.common().retain(), buffer, self.effect()))
    }

    pub unsafe fn int_ptr_add(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(
            if self.machine().is64() { self.machine().int64_add() } else { self.machine().int32_add() },
            a,
            b,
        ))
    }

    pub unsafe fn int_ptr_sub(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(
            if self.machine().is64() { self.machine().int64_sub() } else { self.machine().int32_sub() },
            a,
            b,
        ))
    }
}

impl JSGraphAssembler {
    pub unsafe fn plain_primitive_to_number(&self, value: TNode<Object>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_object_instruction_stream(
            self.plain_primitive_to_number_operator(),
            self.plain_primitive_to_number_builtin_constant(),
            value,
            self.effect(),
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn bitcast_word_to_tagged_signed(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_node(self.machine().bitcast_word_to_tagged_signed(), value))
    }

    pub unsafe fn bitcast_word_to_tagged(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.machine().bitcast_word_to_tagged(),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn bitcast_tagged_to_word(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.machine().bitcast_tagged_to_word(),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn bitcast_tagged_to_word_for_tag_and_smi_bits(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(
            self.graph().new_node_with_node(self.machine().bitcast_tagged_to_word_for_tag_and_smi_bits(), value),
        )
    }

    pub unsafe fn bitcast_maybe_object_to_word(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.machine().bitcast_maybe_object_to_word(),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn deoptimize_if(
        &self,
        reason: DeoptimizeReason,
        feedback: Ptr<FeedbackSource>,
        condition: Ptr<Node>,
        frame_state: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.common().deoptimize_if(reason, feedback),
            condition,
            frame_state,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn deoptimize_if_not(
        &self,
        reason: DeoptimizeReason,
        feedback: Ptr<FeedbackSource>,
        condition: Ptr<Node>,
        frame_state: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.common().deoptimize_unless(reason, feedback),
            condition,
            frame_state,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn call_i32(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        inputs_size: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> TNode<Object> {
        self.call_operator_i32(self.common().call(call_descriptor), inputs_size, inputs)
    }

    // DCHECK_EQ(IrOpcode::Call, op->opcode());
    pub unsafe fn call_operator_i32(
        &self,
        op: Ptr<Operator>,
        inputs_size: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> TNode<Object> {
        self.add_node_as::<Object>(self.graph().new_node_with_input_count(op, inputs_size, inputs, false))
    }

    pub unsafe fn tail_call(&self, call_descriptor: Ptr<CallDescriptor>, inputs_size: i32, inputs: Ptr<Ptr<Node>>) {
        let node = self.add_node(self.graph().new_node_with_input_count(
            self.common().tail_call(call_descriptor),
            inputs_size,
            inputs,
            false,
        ));
        // Unlike connect_unreachable_to_end, the tail_call node terminates a block; to
        // keep it live, it *must* be connected to End (also in Turboprop schedules).
        NodeProperties::merge_control_to_end(self.graph(), self.common(), node);
        // Setting effect, control to nullptr effectively terminates the current block
        // by disallowing the addition of new nodes until a new label has been bound.
        self.initialize_effect_control(Ptr::null(), Ptr::null());
    }

    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn branch_with_critical_safety_check(
        &self,
        condition: Ptr<Node>,
        if_true: Ptr<GraphAssemblerLabel0>,
        if_false: Ptr<GraphAssemblerLabel0>,
    ) {
        let mut hint = BranchHint::None;
        if if_true.is_deferred() != if_false.is_deferred() {
            hint = if if_false.is_deferred() { BranchHint::True } else { BranchHint::False };
        }
        self.branch_impl_branch_semantics(self.default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn runtime_abort(&self, reason: AbortReason) {
        // We used to insert a runtime_abort operation here, but that code was broken.
        // As it's currently not much used (and about to be replaced by turboshaft),
        // we now just insert a debug_break here.
        self.debug_break();
    }

    pub unsafe fn connect_unreachable_to_end(&self) {
        rt::dcheck!(matches!(self.effect().base.arrow().opcode(), IrOpcodeValue::Unreachable));
        let throw_node = self.graph().new_node_control_effect(self.common().throw(), self.effect(), self.control());
        NodeProperties::merge_control_to_end(self.graph(), self.common(), throw_node);
        if OptionalStorageBaseFnFunction_21::has_value(&self.node_changed_callback.base) {
            self.node_changed_callback.deref_mut().call(self.graph().end());
        }
        self.m().control = self.mcgraph().dead();
        self.m().effect = self.control;
    }

    #[inline(always)]
    pub unsafe fn add_cloned_node(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(node.op().has_property(OperatorProperty::Pure));
        self.update_effect_control_with(node);
        node
    }

    /// Adds {node} to the current position and updates assembler's current effect
    /// and control.
    pub unsafe fn add_node(&self, node: Ptr<Node>) -> Ptr<Node> {
        if !self.inline_reducers.empty() && !self.inline_reductions_blocked {
            // Reducers may add new nodes to the graph using this graph assembler,
            // however they should never introduce nodes that need further reduction,
            // so block reduction
            let _scope = rt::scoped(BlockInlineReduction::new(self.p()));
            let mut reduction = Reduction::new(Ptr::null());
            for reducer in rt::values(self.inline_reducers.begin_mut(), self.inline_reducers.end_mut()) {
                reduction = reducer.reduce_with_observe_node_manager(node, Ptr::null());
                if reduction.changed() {
                    break;
                }
            }
            if reduction.changed() {
                let replacement = reduction.replacement();
                if replacement != node {
                    // Replace all uses of node and kill the node to make sure we don't
                    // leave dangling dead uses.
                    NodeProperties::replace_uses(
                        node,
                        replacement,
                        self.effect().to_node_ptr(),
                        self.control().to_node_ptr(),
                        Ptr::null(),
                    );
                    node.kill();
                    return replacement;
                }
            }
        }
        if matches!(node.opcode(), IrOpcodeValue::Terminate) {
            return node;
        }
        self.update_effect_control_with(node);
        node
    }

    pub unsafe fn reset(&self) {
        self.m().effect = Ptr::null();
        self.m().control = Ptr::null();
    }

    pub unsafe fn initialize_effect_control(&self, effect: Ptr<Node>, control: Ptr<Node>) {
        self.m().effect = effect;
        self.m().control = control;
    }
}

impl JSGraphAssembler {
    pub unsafe fn plain_primitive_to_number_operator(&self) -> Ptr<Operator> {
        if !self.to_number_operator.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::PlainPrimitiveToNumber);
            let flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
                StubCallMode::CallCodeObject,
            );
            self.to_number_operator.set(self.common().call(call_descriptor));
        }
        self.to_number_operator.get()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler/graph_assembler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
