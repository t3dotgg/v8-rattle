// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::array::{Array0, Array0_2, array};
use crate::lib::functional::{
    Destroy_2, NewCopy_2, New_3, __policy_func, __policy_storage, function, function_2, function_6, swap,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalFn_20, OptionalStorageBaseFnFunction_21, optional};
use crate::lib::set::SetElementsKind;
use crate::lib::tree::TreeConstIteratorElementsKind;
use crate::lib::utility::__empty;
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitFieldBool2U32};
use crate::src::base::container_utils::{Call, all_of};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::small_vector::{Index, SmallVector};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT, SloppyTNode,
    TNode, TNodeNumber, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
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
use crate::src::compiler::node_observer::ObserveNodeManager;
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
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::handles::handles::Handle;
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
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::SetOncePointer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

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
    pub unsafe fn init_node_array_0(reps: *const Array0<MachineRepresentation, 1>) -> Array0_2<*mut Node> {
        Array0_2::<*mut Node> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData }
    }
}

impl<const VAR_COUNT: usize> GraphAssemblerHelper<VAR_COUNT> {
    #[inline]
    pub unsafe fn init_node_array(reps: *const array<MachineRepresentation, VAR_COUNT>) -> array<*mut Node, VAR_COUNT> {
        array::<*mut Node, VAR_COUNT> { __elems: [std::ptr::null_mut::<Node>(); VAR_COUNT] }
    }
}

pub trait InitNodeArray<T, U>: Sized {
    unsafe fn init_node_array(reps: *const T) -> U;
}

impl InitNodeArray<Array0<MachineRepresentation, 1>, Array0_2<*mut Node>> for GraphAssemblerHelper<0> {
    #[inline(always)]
    unsafe fn init_node_array(reps: *const Array0<MachineRepresentation, 1>) -> Array0_2<*mut Node> {
        GraphAssemblerHelper::<0>::init_node_array_0(reps)
    }
}

impl<const VAR_COUNT: usize> InitNodeArray<array<MachineRepresentation, VAR_COUNT>, array<*mut Node, VAR_COUNT>>
    for GraphAssemblerHelper<VAR_COUNT>
{
    #[inline(always)]
    unsafe fn init_node_array(reps: *const array<MachineRepresentation, VAR_COUNT>) -> array<*mut Node, VAR_COUNT> {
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
        ret: *mut SmallVector<*mut Node, 4>,
        reps: *const SmallVector<MachineRepresentation, 4>,
    ) {
        <SmallVector<*mut Node, 4>>::construct_with_size::<{ INLINE_SIZE_4 }>(
            ret,
            <SmallVector<MachineRepresentation, 4>>::size(reps),
            rt::zeroed!(allocator<*mut Node>),
        );
    }
}

/// Label with statically known count of incoming branches and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel<
    const VAR_COUNT: usize,
    T = array<*mut Node, VAR_COUNT>,
    U = array<MachineRepresentation, VAR_COUNT>,
> {
    pub is_bound: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level: i32,
    pub merged_count: usize,
    pub effect: *mut Node,
    pub control: *mut Node,
    pub bindings: T,
    pub representations: U,
}

pub type GraphAssemblerLabel0 = GraphAssemblerLabel<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>;

pub type GraphAssemblerLabel4294967295 =
    GraphAssemblerLabel<0xffffffff, SmallVector<*mut Node, 4>, SmallVector<MachineRepresentation, 4>>;

impl GraphAssemblerLabel0 {
    #[inline]
    pub unsafe fn count_0(this: *mut Self) -> usize { (*this).representations.size() }
}

impl<const VAR_COUNT: usize> GraphAssemblerLabel<VAR_COUNT> {
    #[inline]
    pub unsafe fn count(this: *mut Self) -> usize { (*this).representations.size() }

    #[inline]
    pub unsafe fn phi_at<T: Copy>(this: *mut Self, index: usize) -> TNode<T> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations[index]));
        TNode::unchecked_cast(Self::phi_at_2(this, index))
    }
}

impl GraphAssemblerLabel4294967295 {
    #[inline]
    pub unsafe fn count_4294967295(this: *mut Self) -> usize {
        <SmallVector<MachineRepresentation, 4>>::size(&raw const (*this).representations)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: *mut SmallVector<MachineRepresentation, 4>,
    ) {
        (*this).is_bound = false;
        (*this).type_ = type_;
        (*this).loop_nesting_level = loop_nesting_level;
        (*this).merged_count = 0;
        GraphAssemblerHelper4294967295::init_node_array(&raw mut (*this).bindings, reps);
        <SmallVector<MachineRepresentation, 4>>::construct_move::<{ INLINE_SIZE_4 }, 4>(
            &raw mut (*this).representations,
            reps,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<MachineRepresentation, 4>>::destroy(&raw mut (*this).representations);
        <SmallVector<*mut Node, 4>>::destroy(&raw mut (*this).bindings);
    }
}

impl<const VAR_COUNT: usize, T: Copy, U: Copy> GraphAssemblerLabel<VAR_COUNT, T, U> {
    #[inline]
    pub unsafe fn is_used(this: *const Self) -> bool { (*this).merged_count > 0 }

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
            effect: std::ptr::null_mut::<Node>(),
            control: std::ptr::null_mut::<Node>(),
            bindings: <GraphAssemblerHelper<VAR_COUNT> as InitNodeArray<U, T>>::init_node_array(&raw const reps),
            representations: reps,
        }
    }

    #[inline]
    pub unsafe fn set_bound(this: *mut Self) { (*this).is_bound = true; }

    #[inline]
    pub unsafe fn is_deferred(this: *const Self) -> bool { matches!((*this).type_, GraphAssemblerLabelType::Deferred) }

    #[inline]
    pub unsafe fn is_loop(this: *const Self) -> bool { matches!((*this).type_, GraphAssemblerLabelType::Loop) }

    pub unsafe fn phi_at_2(this: *mut Self, index: usize) -> *mut Node
    where
        T: Index<*mut Node>,
    {
        *<T as Index<*mut Node>>::index(&raw mut (*this).bindings, index)
    }
}

impl rt::Destroy for GraphAssemblerLabel4294967295 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerLabel4294967295) { GraphAssemblerLabel4294967295::destroy(this) }
}

pub trait Count: Sized {
    unsafe fn count(this: *mut Self) -> usize;
}

impl Count for GraphAssemblerLabel0 {
    #[inline(always)]
    unsafe fn count(this: *mut Self) -> usize { GraphAssemblerLabel0::count_0(this) }
}

impl<const VAR_COUNT: usize> Count for GraphAssemblerLabel<VAR_COUNT> {
    #[inline(always)]
    unsafe fn count(this: *mut Self) -> usize { <GraphAssemblerLabel<VAR_COUNT>>::count(this) }
}

impl Count for GraphAssemblerLabel4294967295 {
    #[inline(always)]
    unsafe fn count(this: *mut Self) -> usize { GraphAssemblerLabel4294967295::count_4294967295(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler {
    pub vptr: *const rt::Table,
    pub temp_zone: *mut Zone,
    pub mcgraph: *mut MachineGraph,
    pub default_branch_semantics: BranchSemantics,
    pub effect: *mut Node,
    pub control: *mut Node,
    /// {node_changed_callback} should be called when a node outside the
    /// subgraph created by the graph assembler changes.
    pub node_changed_callback: OptionalFn_20,
    /// Inline reducers enable reductions to be performed to nodes as they are
    /// added to the graph with the graph assembler.
    pub inline_reducers: ZoneVector<*mut Reducer>,
    pub inline_reductions_blocked: bool,
    /// Track loop information in order to properly mark loop exits with
    /// {loop_exit,loop_exit_effect,loop_exit_value} nodes. The outermost level has
    /// a nesting level of 0. See also GraphAssembler::LoopScope.
    pub loop_nesting_level: i32,
    pub loop_headers: ZoneVector<*mut *mut Node>,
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
pub struct GraphAssemblerLoopScopeTagged {
    pub internal_scope: LoopScopeInternalTagged,
    pub gasm: *mut GraphAssembler,
    pub loop_header_label: GraphAssemblerLabel<2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLoopScope {
    pub internal_scope: LoopScopeInternal,
    pub gasm: *mut GraphAssembler,
    pub loop_header_label: GraphAssemblerLabel<1>,
}

/// The internal scope is only here to increment the graph assembler's
/// nesting level prior to `loop_header_label` creation below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopScopeInternalTagged {
    pub previous_loop_nesting_level: i32,
    pub gasm: *mut GraphAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopScopeInternal {
    pub previous_loop_nesting_level: i32,
    pub gasm: *mut GraphAssembler,
}

impl LoopScopeInternalTagged {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level: (*gasm).loop_nesting_level, gasm };
        (*gasm).loop_nesting_level = (*gasm).loop_nesting_level.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).gasm).loop_nesting_level = (*(*this).gasm).loop_nesting_level.wrapping_sub(1);
    }
}

impl LoopScopeInternal {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level: (*gasm).loop_nesting_level, gasm };
        (*gasm).loop_nesting_level = (*gasm).loop_nesting_level.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).gasm).loop_nesting_level = (*(*this).gasm).loop_nesting_level.wrapping_sub(1);
    }
}

impl GraphAssemblerLoopScopeTagged {
    #[inline]
    pub unsafe fn construct(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope = LoopScopeInternalTagged::new(gasm);
        (*this).gasm = gasm;
        GraphAssembler::make_loop_label_machine_representation(
            &raw mut (*this).loop_header_label,
            gasm,
            MachineRepresentation::Tagged,
            MachineRepresentation::Tagged,
        );
        // This feature may only be used if it has been enabled.
        ZoneVector::<*mut *mut Node>::push_back_move(
            &raw mut (*gasm).loop_headers,
            &mut &raw mut (*this).loop_header_label.control,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneVector::<*mut *mut Node>::pop_back(&raw mut (*(*this).gasm).loop_headers);
        LoopScopeInternalTagged::destroy(&raw mut (*this).internal_scope);
    }

    #[inline]
    pub unsafe fn loop_header_label(this: *mut Self) -> *mut GraphAssemblerLabel<2> {
        &raw mut (*this).loop_header_label
    }
}

impl GraphAssemblerLoopScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope = LoopScopeInternal::new(gasm);
        (*this).gasm = gasm;
        GraphAssembler::make_loop_label(&raw mut (*this).loop_header_label, gasm, MachineRepresentation::Tagged);
        // This feature may only be used if it has been enabled.
        ZoneVector::<*mut *mut Node>::push_back_move(
            &raw mut (*gasm).loop_headers,
            &mut &raw mut (*this).loop_header_label.control,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneVector::<*mut *mut Node>::pop_back(&raw mut (*(*this).gasm).loop_headers);
        LoopScopeInternal::destroy(&raw mut (*this).internal_scope);
    }

    #[inline]
    pub unsafe fn loop_header_label(this: *mut Self) -> *mut GraphAssemblerLabel<1> {
        &raw mut (*this).loop_header_label
    }
}

impl rt::Destroy for GraphAssemblerLoopScopeTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerLoopScopeTagged) { GraphAssemblerLoopScopeTagged::destroy(this) }
}

impl rt::Destroy for GraphAssemblerLoopScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerLoopScope) { GraphAssemblerLoopScope::destroy(this) }
}

/// Upon destruction, restores effect and control to the state at construction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestoreEffectControlScope {
    pub gasm: *mut GraphAssembler,
    pub effect: Effect,
    pub control: Control,
}

impl RestoreEffectControlScope {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        Self { gasm, effect: GraphAssembler::effect(gasm), control: GraphAssembler::control(gasm) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).gasm).effect = (*this).effect.base.to_node_ptr();
        (*(*this).gasm).control = (*this).control.base.to_node_ptr();
    }
}

impl rt::Destroy for RestoreEffectControlScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RestoreEffectControlScope) { RestoreEffectControlScope::destroy(this) }
}

impl GraphAssembler {
    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { unreachable!() }

    /// Create label.
    #[inline]
    pub unsafe fn make_label_for(ret: *mut GraphAssemblerLabel0, this: *mut Self, type_: GraphAssemblerLabelType) {
        let reps_array =
            Array0::<MachineRepresentation, 1> { __elems: [__empty { _empty: 0 }; 1], _of: std::marker::PhantomData };
        *ret = GraphAssemblerLabel0::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<3>,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_3: MachineRepresentation,
        reps_4: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 3> { __elems: [reps, reps_3, reps_4] };
        *ret = <GraphAssemblerLabel<3>>::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_machine_representation_graph_assembler_label_type(
        ret: *mut GraphAssemblerLabel<2>,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 2> { __elems: [reps, reps_3] };
        *ret = <GraphAssemblerLabel<2>>::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_graph_assembler_label_type(
        ret: *mut GraphAssemblerLabel<1>,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 1> { __elems: [reps] };
        *ret = <GraphAssemblerLabel<1>>::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_with_reps(
        ret: *mut GraphAssemblerLabel4294967295,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: *mut SmallVector<MachineRepresentation, 4>,
    ) {
        {
            rt::temp!(t, SmallVector<MachineRepresentation, 4>);
            GraphAssemblerLabel4294967295::construct(ret, type_, (*this).loop_nesting_level, {
                <SmallVector<MachineRepresentation, 4>>::construct_move::<{ INLINE_SIZE_4 }, 4>(t.p(), reps);
                t.live()
            });
        }
    }

    /// Convenience wrapper for creating non-deferred labels.
    #[inline]
    pub unsafe fn make_label(ret: *mut GraphAssemblerLabel0, this: *mut Self) {
        Self::make_label_for(ret, this, GraphAssemblerLabelType::NonDeferred);
    }

    #[inline]
    pub unsafe fn make_label_machine_representation_small_vector(
        ret: *mut GraphAssemblerLabel4294967295,
        this: *mut Self,
        reps: *mut SmallVector<MachineRepresentation, 4>,
    ) {
        {
            rt::temp!(t, SmallVector<MachineRepresentation, 4>);
            <SmallVector<MachineRepresentation, 4>>::construct_copy_machine_representation(t.p(), reps);
            Self::make_label_for_with_reps(ret, this, GraphAssemblerLabelType::NonDeferred, t.live());
        }
    }

    #[inline]
    pub unsafe fn make_label_machine_representation_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<3>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_machine_representation(
            ret,
            this,
            GraphAssemblerLabelType::NonDeferred,
            reps,
            reps_2,
            reps_3,
        );
    }

    #[inline]
    pub unsafe fn make_label_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<2>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_graph_assembler_label_type(
            ret,
            this,
            GraphAssemblerLabelType::NonDeferred,
            reps,
            reps_2,
        );
    }

    #[inline]
    pub unsafe fn make_label_machine_representation(
        ret: *mut GraphAssemblerLabel<1>,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::make_label_for_graph_assembler_label_type(ret, this, GraphAssemblerLabelType::NonDeferred, reps);
    }

    /// Convenience wrapper for creating loop labels.
    #[inline]
    pub unsafe fn make_loop_label_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<3>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_machine_representation(
            ret,
            this,
            GraphAssemblerLabelType::Loop,
            reps,
            reps_2,
            reps_3,
        );
    }

    #[inline]
    pub unsafe fn make_loop_label_machine_representation(
        ret: *mut GraphAssemblerLabel<2>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_graph_assembler_label_type(
            ret,
            this,
            GraphAssemblerLabelType::Loop,
            reps,
            reps_2,
        );
    }

    #[inline]
    pub unsafe fn make_loop_label(ret: *mut GraphAssemblerLabel<1>, this: *mut Self, reps: MachineRepresentation) {
        Self::make_label_for_graph_assembler_label_type(ret, this, GraphAssemblerLabelType::Loop, reps);
    }

    /// Convenience wrapper for creating deferred labels.
    #[inline]
    pub unsafe fn make_deferred_label(ret: *mut GraphAssemblerLabel0, this: *mut Self) {
        Self::make_label_for(ret, this, GraphAssemblerLabelType::Deferred);
    }

    #[inline]
    pub unsafe fn make_deferred_label_machine_representation(
        ret: *mut GraphAssemblerLabel<1>,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::make_label_for_graph_assembler_label_type(ret, this, GraphAssemblerLabelType::Deferred, reps);
    }

    #[inline]
    pub unsafe fn type_guard<T: Copy>(this: *mut Self, type_: Type, value: TNode<T>) -> TNode<T> {
        TNode::<T>::unchecked_cast(Self::type_guard_node(this, type_, value.to_node_ptr()))
    }

    #[inline]
    pub unsafe fn add_node<T: Copy>(this: *mut Self, node: *mut Node) -> TNode<T> {
        TNode::<T>::unchecked_cast(Self::add_node_2(this, node))
    }

    pub unsafe fn merge_state<T: Copy>(this: *mut Self, label: *mut GraphAssemblerLabel<1>, vars: TNode<T>) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<1>>::count(label);
        let mut var_array = array::<*mut Node, 1> { __elems: [vars.to_node_ptr()] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node_2(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node_2(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 1>::index(&raw mut var_array, i) = Self::add_node_2(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 1>::index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<1>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 1>::index_const(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 1>::index(&raw mut var_array, i),
                            *array::<*mut Node, 1>::index(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 1>::index(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 1>::index(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 1>::index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i) = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 1>::index_const(&raw const (*label).representations, i),
                        2,
                    ),
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    *array::<*mut Node, 1>::index(&raw mut var_array, i),
                    (*label).control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 1>::index(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 1>::index_const(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 1>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 1>::index(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 1>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 1>::index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(*array::<*mut Node, 1>::index(&raw mut (*label).bindings, i), new_type);
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    /// Basic control operations.
    pub unsafe fn bind<const VAR_COUNT: usize, T: Copy, U: Copy>(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<VAR_COUNT, T, U>,
    ) where
        GraphAssemblerLabel<VAR_COUNT, T, U>: Count,
        T: Index<*mut Node>,
    {
        (*this).control = (*label).control;
        (*this).effect = (*label).effect;
        GraphAssemblerLabel::<VAR_COUNT, T, U>::set_bound(label);
        if (*label).merged_count > 1 || GraphAssemblerLabel::<VAR_COUNT, T, U>::is_loop(label) {
            Self::add_node_2(this, (*label).control);
            Self::add_node_2(this, (*label).effect);
            let mut i: usize = 0;
            while i < <GraphAssemblerLabel<VAR_COUNT, T, U> as Count>::count(label) {
                Self::add_node_2(this, *<T as Index<*mut Node>>::index(&raw mut (*label).bindings, i));
                i += 1;
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            (*this).control = Self::add_node_2(
                this,
                TFGraph::new_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 1),
                    Self::control(this),
                ),
            );
        }
    }

    pub unsafe fn branch_with_hint<T: Copy>(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel<1>,
        if_false: *mut GraphAssemblerLabel<1>,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        Self::branch_impl::<T>(this, (*this).default_branch_semantics, condition, if_true, if_false, hint, vars);
    }

    pub unsafe fn branch_impl<T: Copy>(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel<1>,
        if_false: *mut GraphAssemblerLabel<1>,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state::<T>(this, if_true, vars);
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        Self::merge_state::<T>(this, if_false, vars);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto<Vars0: Copy>(this: *mut Self, label: *mut GraphAssemblerLabel<1>, vars: Vars0)
    where
        Self: MergeState<Vars0>,
    {
        <Self as MergeState<Vars0>>::merge_state(this, label, vars);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    // Control helpers.

    /// {GotoIf(c, l, h)} is equivalent to {branch_with_hint(c, l, templ, h);
    /// Bind(templ)}.
    pub unsafe fn goto_if_with_hint<Vars0: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<1>,
        hint: BranchHint,
        vars: Vars0,
    ) where
        Self: MergeState<Vars0>,
    {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        <Self as MergeState<Vars0>>::merge_state(this, label, vars);
        (*this).control = Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    /// {GotoIfNot(c, l, h)} is equivalent to {branch_with_hint(c, templ, l, h);
    /// Bind(templ)}.
    /// The branch hint refers to the expected outcome of the provided condition,
    /// so {GotoIfNot(..., BranchHint::kTrue)} means "optimize for the case where
    /// the branch is *not* taken".
    pub unsafe fn goto_if_not_with_hint<Vars0: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<1>,
        hint: BranchHint,
        vars: Vars0,
    ) where
        Self: MergeState<Vars0>,
    {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        <Self as MergeState<Vars0>>::merge_state(this, label, vars);
        (*this).control = Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            ),
        );
    }

    /// {GotoIf(c, l)} is equivalent to {Branch(c, l, templ);Bind(templ)}.
    pub unsafe fn goto_if<Vars0: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<1>,
        vars: Vars0,
    ) where
        Self: MergeState<Vars0>,
    {
        let hint: BranchHint =
            if <GraphAssemblerLabel<1>>::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        Self::goto_if_with_hint::<Vars0>(this, condition, label, hint, vars);
    }

    /// {GotoIfNot(c, l)} is equivalent to {Branch(c, templ, l);Bind(templ)}.
    pub unsafe fn goto_if_not<Vars0: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<1>,
        vars: Vars0,
    ) where
        Self: MergeState<Vars0>,
    {
        let hint: BranchHint =
            if <GraphAssemblerLabel<1>>::is_deferred(label) { BranchHint::True } else { BranchHint::None };
        Self::goto_if_not_with_hint::<Vars0>(this, condition, label, hint, vars);
    }

    #[inline]
    pub unsafe fn has_active_block(this: *const Self) -> bool {
        // This is false if the current block has been terminated (e.g. by a Goto or
        // Unreachable). In that case, a new label must be bound before we can
        // continue emitting nodes.
        !Self::control(this).base.to_node_ptr().is_null()
    }

    /// Updates current effect and control based on outputs of {node}.
    #[inline(always)]
    pub unsafe fn update_effect_control_with(this: *mut Self, node: *mut Node) {
        if Operator::effect_output_count(Node::op(node)) > 0 {
            (*this).effect = node;
        }
        if Operator::control_output_count(Node::op(node)) > 0 {
            (*this).control = node;
        }
    }

    #[inline]
    pub unsafe fn control(this: *const Self) -> Control { Control::new((*this).control) }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> Effect { Effect::new((*this).effect) }

    #[inline]
    pub unsafe fn mcgraph(this: *const Self) -> *mut MachineGraph { (*this).mcgraph }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { MachineGraph::graph((*this).mcgraph) }

    #[inline]
    pub unsafe fn temp_zone(this: *const Self) -> *mut Zone { (*this).temp_zone }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { MachineGraph::common(Self::mcgraph(this)) }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::mcgraph(this))
    }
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
    type_info: std::ptr::null(),
    slots: GraphAssemblerVtable {
        destroy: GraphAssembler::destroy,
        delete: |p0| unsafe {
            GraphAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        simplified: GraphAssembler::simplified,
    },
},));

impl GraphAssembler {
    pub unsafe fn merge_state_graph_assembler_label(this: *mut Self, label: *mut GraphAssemblerLabel0) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = GraphAssemblerLabel0::count_0(label);
        let mut var_array =
            Array0_2::<*mut Node> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node_2(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node_2(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *Array0_2::<*mut Node>::index(&raw mut var_array, i) = Self::add_node_2(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *Array0_2::<*mut Node>::index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel0::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(Self::common(this), *(*label).representations.index_const(i), 2),
                            *Array0_2::<*mut Node>::index(&raw mut var_array, i),
                            *Array0_2::<*mut Node>::index(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                        1,
                        *Array0_2::<*mut Node>::index(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*Array0_2::<*mut Node>::index(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i) =
                    *Array0_2::<*mut Node>::index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i) = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), *(*label).representations.index_const(i), 2),
                    *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    *Array0_2::<*mut Node>::index(&raw mut var_array, i),
                    (*label).control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *Array0_2::<*mut Node>::index(&raw mut var_array, i),
                );
                Node::append_input(
                    *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *(*label).representations.index_const(i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*Array0_2::<*mut Node>::index(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*Array0_2::<*mut Node>::index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(*Array0_2::<*mut Node>::index(&raw mut (*label).bindings, i), new_type);
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node_ptr_small_vector(
        this: *mut Self,
        label: *mut GraphAssemblerLabel4294967295,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = GraphAssemblerLabel4294967295::count_4294967295(label);
        rt::object!(
            SmallVector<*mut Node, 4>,
            var_array = <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(vars)
        );
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node_2(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node_2(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *<SmallVector<*mut Node, 4>>::index(var_array, i) = Self::add_node_2(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *<SmallVector<*mut Node, 4>>::index(var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel4294967295::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *<SmallVector<MachineRepresentation, 4>>::index_const(
                                    &raw const (*label).representations,
                                    i,
                                ),
                                2,
                            ),
                            *<SmallVector<*mut Node, 4>>::index(var_array, i),
                            *<SmallVector<*mut Node, 4>>::index(var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i),
                        1,
                        *<SmallVector<*mut Node, 4>>::index(var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*<SmallVector<*mut Node, 4>>::index(var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i) =
                    *<SmallVector<*mut Node, 4>>::index(var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i) =
                    TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(
                            Self::common(this),
                            *<SmallVector<MachineRepresentation, 4>>::index_const(
                                &raw const (*label).representations,
                                i,
                            ),
                            2,
                        ),
                        *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i),
                        *<SmallVector<*mut Node, 4>>::index(var_array, i),
                        (*label).control,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *<SmallVector<*mut Node, 4>>::index(var_array, i),
                );
                Node::append_input(
                    *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *<SmallVector<MachineRepresentation, 4>>::index_const(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*<SmallVector<*mut Node, 4>>::index(var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*<SmallVector<*mut Node, 4>>::index(var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(
                        *<SmallVector<*mut Node, 4>>::index(&raw mut (*label).bindings, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }
}

pub trait MergeState<Vars0>: Sized {
    unsafe fn merge_state(this: *mut GraphAssembler, label: *mut GraphAssemblerLabel<1>, vars: Vars0);
}

impl GraphAssembler {
    pub unsafe fn merge_state_number(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<2>,
        vars: TNodeNumber,
        vars_3: TNode<Object>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<2>>::count(label);
        let mut var_array = array::<*mut Node, 2> { __elems: [vars.to_node_ptr(), vars_3.to_node_ptr()] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node_2(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node_2(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 2>::index(&raw mut var_array, i) = Self::add_node_2(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 2>::index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<2>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 2>::index_const(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 2>::index(&raw mut var_array, i),
                            *array::<*mut Node, 2>::index(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 2>::index(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 2>::index(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 2>::index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i) = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 2>::index_const(&raw const (*label).representations, i),
                        2,
                    ),
                    *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i),
                    *array::<*mut Node, 2>::index(&raw mut var_array, i),
                    (*label).control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 2>::index(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 2>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 2>::index_const(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 2>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 2>::index(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 2>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 2>::index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(*array::<*mut Node, 2>::index(&raw mut (*label).bindings, i), new_type);
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node_ptr_node(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<3>,
        vars: *mut Node,
        vars_3: *mut Node,
        vars_4: *mut Node,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<3>>::count(label);
        let mut var_array = array::<*mut Node, 3> { __elems: [vars, vars_3, vars_4] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node_2(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node_2(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 3>::index(&raw mut var_array, i) = Self::add_node_2(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 3>::index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<3>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 3>::index_const(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 3>::index(&raw mut var_array, i),
                            *array::<*mut Node, 3>::index(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 3>::index(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 3>::index(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 3>::index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i) = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 3>::index_const(&raw const (*label).representations, i),
                        2,
                    ),
                    *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i),
                    *array::<*mut Node, 3>::index(&raw mut var_array, i),
                    (*label).control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 3>::index(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 3>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 3>::index_const(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 3>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 3>::index(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 3>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 3>::index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(*array::<*mut Node, 3>::index(&raw mut (*label).bindings, i), new_type);
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node_ptr_graph_assembler_label(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<1>,
        vars: *mut Node,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<1>>::count(label);
        let mut var_array = array::<*mut Node, 1> { __elems: [vars] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node_2(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node_2(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 1>::index(&raw mut var_array, i) = Self::add_node_2(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 1>::index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<1>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 1>::index_const(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 1>::index(&raw mut var_array, i),
                            *array::<*mut Node, 1>::index(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 1>::index(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 1>::index(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 1>::index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i) = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 1>::index_const(&raw const (*label).representations, i),
                        2,
                    ),
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    *array::<*mut Node, 1>::index(&raw mut var_array, i),
                    (*label).control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 1>::index(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 1>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 1>::index_const(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 1>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 1>::index(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 1>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 1>::index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(*array::<*mut Node, 1>::index(&raw mut (*label).bindings, i), new_type);
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }
}

impl<T: Copy> MergeState<TNode<T>> for GraphAssembler {
    #[inline(always)]
    unsafe fn merge_state(this: *mut Self, label: *mut GraphAssemblerLabel<1>, vars: TNode<T>) {
        GraphAssembler::merge_state::<T>(this, label, vars)
    }
}

impl MergeState<*mut Node> for GraphAssembler {
    #[inline(always)]
    unsafe fn merge_state(this: *mut Self, label: *mut GraphAssemblerLabel<1>, vars: *mut Node) {
        GraphAssembler::merge_state_node_ptr_graph_assembler_label(this, label, vars)
    }
}

impl GraphAssembler {
    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn branch(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
    ) {
        let mut hint = BranchHint::None;
        if GraphAssemblerLabel0::is_deferred(if_true) != GraphAssemblerLabel0::is_deferred(if_false) {
            hint = if GraphAssemblerLabel0::is_deferred(if_false) { BranchHint::True } else { BranchHint::False };
        }
        Self::branch_impl_branch_semantics(this, (*this).default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn branch_with_hint_node(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        Self::branch_impl_branch_semantics(this, (*this).default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn machine_branch(
        this: *mut Self,
        condition: TNode<Word32T>,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        Self::branch_impl_branch_semantics(
            this,
            BranchSemantics::Machine,
            condition.to_node_ptr(),
            if_true,
            if_false,
            hint,
        );
    }

    pub unsafe fn branch_impl_branch_semantics(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, if_true);
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, if_false);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_graph_assembler_label(this: *mut Self, label: *mut GraphAssemblerLabel0) {
        Self::merge_state_graph_assembler_label(this, label);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_node_ptr_small_vector(
        this: *mut Self,
        label: *mut GraphAssemblerLabel4294967295,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        {
            rt::temp!(t, SmallVector<*mut Node, 4>);
            <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), vars);
            Self::merge_state_node_ptr_small_vector(this, label, t.live());
        }
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_number(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<2>,
        vars: TNodeNumber,
        vars_3: TNode<Object>,
    ) {
        Self::merge_state_number(this, label, vars, vars_3);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_node_ptr(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<3>,
        vars: *mut Node,
        vars_3: *mut Node,
        vars_4: *mut Node,
    ) {
        Self::merge_state_node_ptr_node(this, label, vars, vars_3, vars_4);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_if_with_hint_branch_hint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, label);
        (*this).control = Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn goto_if_with_hint_graph_assembler_dynamic_label(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel4294967295,
        hint: BranchHint,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        {
            rt::temp!(t, SmallVector<*mut Node, 4>);
            <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), vars);
            Self::merge_state_node_ptr_small_vector(this, label, t.live());
        }
        (*this).control = Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn goto_if_with_hint_node(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<3>,
        hint: BranchHint,
        vars: *mut Node,
        vars_5: *mut Node,
        vars_6: *mut Node,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state_node_ptr_node(this, label, vars, vars_5, vars_6);
        (*this).control = Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn goto_if_not_with_hint_node(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, label);
        (*this).control = Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn goto_if_2(this: *mut Self, condition: *mut Node, label: *mut GraphAssemblerLabel0) {
        let hint: BranchHint =
            if GraphAssemblerLabel0::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        Self::goto_if_with_hint_branch_hint(this, condition, label, hint);
    }

    pub unsafe fn goto_if_graph_assembler_dynamic_label(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel4294967295,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel4294967295::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        {
            rt::temp!(t, SmallVector<*mut Node, 4>);
            <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), vars);
            Self::goto_if_with_hint_graph_assembler_dynamic_label(this, condition, label, hint, t.live());
        }
    }

    pub unsafe fn goto_if_node(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<3>,
        vars: *mut Node,
        vars_4: *mut Node,
        vars_5: *mut Node,
    ) {
        let hint: BranchHint =
            if <GraphAssemblerLabel<3>>::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        Self::goto_if_with_hint_node(this, condition, label, hint, vars, vars_4, vars_5);
    }

    pub unsafe fn goto_if_not_node(this: *mut Self, condition: *mut Node, label: *mut GraphAssemblerLabel0) {
        let hint: BranchHint =
            if GraphAssemblerLabel0::is_deferred(label) { BranchHint::True } else { BranchHint::None };
        Self::goto_if_not_with_hint_node(this, condition, label, hint);
    }

    pub unsafe fn call_object(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Context>,
    ) -> TNode<Object> {
        let op = CommonOperatorBuilder::call(Self::common(this), call_descriptor);
        Self::call_operator_object(this, op, first_arg, args, args_4, args_5, args_6, args_7)
    }

    pub unsafe fn call_node(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode<Object> {
        let op = CommonOperatorBuilder::call(Self::common(this), call_descriptor);
        Self::call_operator_node(this, op, first_arg, args)
    }

    pub unsafe fn call_operator_object(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Context>,
    ) -> TNode<Object> {
        let mut args_array: [*mut Node; 8] = [
            first_arg,
            args.to_node_ptr(),
            args_4.to_node_ptr(),
            args_5.to_node_ptr(),
            args_6.to_node_ptr(),
            args_7.to_node_ptr(),
            Self::effect(this).base.to_node_ptr(),
            Self::control(this).base.to_node_ptr(),
        ];
        let size = ((1usize + 5) as i32)
            .wrapping_add(Operator::effect_input_count(op))
            .wrapping_add(Operator::control_input_count(op));
        Self::call_operator_i32(this, op, size, &raw mut args_array as *mut *mut Node)
    }

    pub unsafe fn call_operator_node(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode<Object> {
        let mut args_array: [*mut Node; 4] =
            [first_arg, args, Self::effect(this).base.to_node_ptr(), Self::control(this).base.to_node_ptr()];
        let size = ((1usize + 1) as i32)
            .wrapping_add(Operator::effect_input_count(op))
            .wrapping_add(Operator::control_input_count(op));
        Self::call_operator_i32(this, op, size, &raw mut args_array as *mut *mut Node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler {
    pub base: GraphAssembler,
    pub broker: *mut JSHeapBroker,
    pub jsgraph: *mut JSGraph,
    pub to_number_operator: SetOncePointer<Operator>,
    pub outermost_catch_scope: CatchScope,
    pub outermost_handler: *mut Node,
    pub catch_scope: *mut CatchScope,
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JS_GRAPH_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        CatchScope::destroy(&raw mut (*this).outermost_catch_scope);
        GraphAssembler::destroy(this as *mut GraphAssembler);
    }
}

/// A catch scope represents a single catch handler. The handler can be
/// custom catch logic within the reduction itself; or a catch handler in the
/// outside graph into which the reduction will be integrated (in this case
/// the scope is called 'outermost').
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchScope {
    pub gasm: *mut JSGraphAssembler,
    pub parent: *mut CatchScope,
    pub has_handler: bool,
    pub if_exception_nodes: ZoneVector<*mut Node>,
}

impl CatchScope {
    /// Only used to partially construct the outermost scope.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            gasm: std::ptr::null_mut::<JSGraphAssembler>(),
            parent: std::ptr::null_mut::<Self>(),
            has_handler: false,
            if_exception_nodes: ZoneVector::<*mut Node>::new(zone),
        }
    }

    /// For all inner scopes.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, gasm: *mut JSGraphAssembler) {
        (*this).gasm = gasm;
        (*this).parent = (*gasm).catch_scope;
        (*this).has_handler = true;
        (*this).if_exception_nodes = ZoneVector::<*mut Node>::new(zone);
        (*(*this).gasm).catch_scope = this;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).gasm).catch_scope = (*this).parent; }

    #[inline]
    pub unsafe fn outermost(ret: *mut Self, zone: *mut Zone) { *ret = Self::new(zone); }

    #[inline]
    pub unsafe fn inner(ret: *mut Self, zone: *mut Zone, gasm: *mut JSGraphAssembler) {
        Self::construct(ret, zone, gasm);
    }

    #[inline]
    pub unsafe fn has_handler(this: *const Self) -> bool { (*this).has_handler }

    /// Should only be used to initialize the outermost scope (inner scopes
    /// always have a handler and are passed the gasm pointer at construction).
    #[inline]
    pub unsafe fn set_has_handler(this: *mut Self, v: bool) { (*this).has_handler = v; }

    #[inline]
    pub unsafe fn set_gasm(this: *mut Self, v: *mut JSGraphAssembler) { (*this).gasm = v; }

    #[inline]
    pub unsafe fn has_exceptional_control_flow(this: *const Self) -> bool {
        !ZoneVector::<*mut Node>::empty(&raw const (*this).if_exception_nodes)
    }

    #[inline]
    pub unsafe fn register_if_exception_node(this: *mut Self, if_exception: *mut Node) {
        ZoneVector::<*mut Node>::push_back(&raw mut (*this).if_exception_nodes, &raw const if_exception);
    }

    #[inline]
    pub unsafe fn merge_exceptional_paths(
        this: *mut Self,
        exception_out: *mut TNode<Object>,
        effect_out: *mut Effect,
        control_out: *mut Control,
    ) {
        let size = ZoneVector::<*mut Node>::size(&raw const (*this).if_exception_nodes) as i32;
        if size == 1 {
            // No merge needed.
            let e = *ZoneVector::<*mut Node>::at(&raw mut (*this).if_exception_nodes, 0);
            *exception_out = TNode::<Object>::unchecked_cast(e);
            *effect_out = Effect::new(e);
            *control_out = Control::new(e);
        } else {
            let merge = TFGraph::new_node_with_input_count(
                GraphAssembler::graph((*this).gasm as *const GraphAssembler),
                CommonOperatorBuilder::merge(GraphAssembler::common((*this).gasm as *const GraphAssembler), size),
                size,
                ZoneVector::<*mut Node>::data(&raw mut (*this).if_exception_nodes),
                false,
            );
            // These phis additionally take {merge} as an input. Temporarily add
            // it to the list.
            ZoneVector::<*mut Node>::push_back(&raw mut (*this).if_exception_nodes, &raw const merge);
            let size_with_merge = ZoneVector::<*mut Node>::size(&raw const (*this).if_exception_nodes) as i32;
            let ephi = TFGraph::new_node_with_input_count(
                GraphAssembler::graph((*this).gasm as *const GraphAssembler),
                CommonOperatorBuilder::effect_phi(GraphAssembler::common((*this).gasm as *const GraphAssembler), size),
                size_with_merge,
                ZoneVector::<*mut Node>::data(&raw mut (*this).if_exception_nodes),
                false,
            );
            let phi = TFGraph::new_node_with_input_count(
                GraphAssembler::graph((*this).gasm as *const GraphAssembler),
                CommonOperatorBuilder::phi(
                    GraphAssembler::common((*this).gasm as *const GraphAssembler),
                    MachineRepresentation::Tagged,
                    size,
                ),
                size_with_merge,
                ZoneVector::<*mut Node>::data(&raw mut (*this).if_exception_nodes),
                false,
            );
            ZoneVector::<*mut Node>::pop_back(&raw mut (*this).if_exception_nodes);
            *exception_out = TNode::<Object>::unchecked_cast(phi);
            *effect_out = Effect::new(ephi);
            *control_out = Control::new(merge);
        }
    }
}

impl rt::Destroy for CatchScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CatchScope) { CatchScope::destroy(this) }
}

/// TODO(jgruber): Currently IfBuilder0 and IfBuilder1 are implemented as
/// separate classes. If, in the future, we encounter additional use cases that
/// return more than 1 value, we should merge these back into a single variadic
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfBuilder0 {
    pub gasm: *mut JSGraphAssembler,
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
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode<Boolean>, negate_cond: bool) -> Self {
        Self {
            gasm,
            cond,
            negate_cond,
            initial_effect: GraphAssembler::effect(gasm as *const GraphAssembler),
            initial_control: GraphAssembler::control(gasm as *const GraphAssembler),
            hint: BranchHint::None,
            then_body: function_6::new(),
            else_body: function_6::new(),
        }
    }

    #[inline]
    pub unsafe fn expect_true(this: *mut Self) -> *mut Self {
        (*this).hint = BranchHint::True;
        this
    }

    #[inline]
    pub unsafe fn expect_false(this: *mut Self) -> *mut Self {
        (*this).hint = BranchHint::False;
        this
    }

    #[inline]
    pub unsafe fn then(this: *mut Self, body: *const function_6) -> *mut Self {
        function_6::assign(&raw mut (*this).then_body, body);
        this
    }

    #[inline]
    pub unsafe fn else_(this: *mut Self, body: *const function_6) -> *mut Self {
        function_6::assign(&raw mut (*this).else_body, body);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            // Ensure correct usage: effect/control must not have been modified while
            // the IfBuilder0 instance is alive.
            // Unlike IfBuilder1, this supports an empty then or else body. This is
            // possible since the merge does not take any value inputs.
            if (*this).negate_cond {
                swap::<function_6>(&raw mut (*this).then_body, &raw mut (*this).else_body);
            }
            rt::local!(if_true, GraphAssemblerLabel0);
            if matches!((*this).hint, BranchHint::False) {
                GraphAssembler::make_deferred_label(if_true, (*this).gasm as *mut GraphAssembler);
            } else {
                GraphAssembler::make_label(if_true, (*this).gasm as *mut GraphAssembler);
            }
            rt::local!(if_false, GraphAssemblerLabel0);
            if matches!((*this).hint, BranchHint::True) {
                GraphAssembler::make_deferred_label(if_false, (*this).gasm as *mut GraphAssembler);
            } else {
                GraphAssembler::make_label(if_false, (*this).gasm as *mut GraphAssembler);
            }
            rt::local!(GraphAssemblerLabel0, merge = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler));
            if !matches!((*this).hint, BranchHint::None) {
                GraphAssembler::branch_with_hint_node(
                    (*this).gasm as *mut GraphAssembler,
                    (*this).cond.to_node_ptr(),
                    if_true,
                    if_false,
                    (*this).hint,
                );
            } else {
                GraphAssembler::branch(
                    (*this).gasm as *mut GraphAssembler,
                    (*this).cond.to_node_ptr(),
                    if_true,
                    if_false,
                );
            }
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                if_true,
            );
            if function_6::to_bool(&raw const (*this).then_body) {
                function_6::call(&raw const (*this).then_body);
            }
            if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
                GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, merge);
            }
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                if_false,
            );
            if function_6::to_bool(&raw const (*this).else_body) {
                function_6::call(&raw const (*this).else_body);
            }
            if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
                GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, merge);
            }
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                merge,
            );
        }
        function_6::destroy(&raw mut (*this).else_body);
        function_6::destroy(&raw mut (*this).then_body);
    }
}

impl rt::Destroy for IfBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut IfBuilder0) { IfBuilder0::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssemblerIfBuilder1<T, Cond> {
    pub gasm: *mut JSGraphAssembler,
    pub cond: TNode<Cond>,
    pub negate_cond: bool,
    pub hint: BranchHint,
    pub then_body: function_2<TNode<T>>,
    pub else_body: function_2<TNode<T>>,
    pub _of: std::marker::PhantomData<(T, Cond)>,
}

impl<T: Copy, Cond: Copy> JSGraphAssemblerIfBuilder1<T, Cond> {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode<Cond>, negate_cond: bool) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        Self {
            gasm,
            cond,
            negate_cond,
            hint: BranchHint::None,
            then_body: function_2::<TNode<T>>::new(),
            else_body: function_2::<TNode<T>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expect_true(this: *mut Self) -> *mut Self {
        (*this).hint = BranchHint::True;
        this
    }

    #[inline]
    pub unsafe fn expect_false(this: *mut Self) -> *mut Self {
        (*this).hint = BranchHint::False;
        this
    }

    #[inline]
    pub unsafe fn then(this: *mut Self, body: *const function_2<TNode<T>>) -> *mut Self
    where
        function_2<TNode<T>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2,
    {
        function_2::<TNode<T>>::assign(&raw mut (*this).then_body, body);
        this
    }

    #[inline]
    pub unsafe fn else_(this: *mut Self, body: *const function_2<TNode<T>>) -> *mut Self
    where
        function_2<TNode<T>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2,
    {
        function_2::<TNode<T>>::assign(&raw mut (*this).else_body, body);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_2,
    {
        function_2::<TNode<T>>::destroy(&raw mut (*this).else_body);
        function_2::<TNode<T>>::destroy(&raw mut (*this).then_body);
    }
}

impl<T: Copy> JSGraphAssemblerIfBuilder1<T, Word32T> {
    #[inline]
    pub unsafe fn value<const N: u8>(this: *mut Self) -> TNode<T> {
        if (*this).negate_cond {
            swap::<function_2<TNode<T>>>(&raw mut (*this).then_body, &raw mut (*this).else_body);
        }
        rt::local!(if_true, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::False) {
            GraphAssembler::make_deferred_label(if_true, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_true, (*this).gasm as *mut GraphAssembler);
        }
        rt::local!(if_false, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::True) {
            GraphAssembler::make_deferred_label(if_false, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_false, (*this).gasm as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut merge,
            (*this).gasm as *mut GraphAssembler,
            MachineRepresentation::machine_representation(N),
        );
        GraphAssembler::machine_branch(
            (*this).gasm as *mut GraphAssembler,
            (*this).cond,
            if_true,
            if_false,
            (*this).hint,
        );
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            if_true,
        );
        let then_result = function_2::<TNode<T>>::call(&raw const (*this).then_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto::<TNode<T>>((*this).gasm as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            if_false,
        );
        let else_result = function_2::<TNode<T>>::call(&raw const (*this).else_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto::<TNode<T>>((*this).gasm as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            &raw mut merge,
        );
        <GraphAssemblerLabel<1>>::phi_at::<T>(&raw mut merge, 0)
    }
}

impl<T: Copy> JSGraphAssemblerIfBuilder1<T, Boolean> {
    #[inline]
    pub unsafe fn value_2<const N: u8>(this: *mut Self) -> TNode<T> {
        if (*this).negate_cond {
            swap::<function_2<TNode<T>>>(&raw mut (*this).then_body, &raw mut (*this).else_body);
        }
        rt::local!(if_true, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::False) {
            GraphAssembler::make_deferred_label(if_true, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_true, (*this).gasm as *mut GraphAssembler);
        }
        rt::local!(if_false, GraphAssemblerLabel0);
        if matches!((*this).hint, BranchHint::True) {
            GraphAssembler::make_deferred_label(if_false, (*this).gasm as *mut GraphAssembler);
        } else {
            GraphAssembler::make_label(if_false, (*this).gasm as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut merge,
            (*this).gasm as *mut GraphAssembler,
            MachineRepresentation::machine_representation(N),
        );
        if !matches!((*this).hint, BranchHint::None) {
            GraphAssembler::branch_with_hint_node(
                (*this).gasm as *mut GraphAssembler,
                (*this).cond.to_node_ptr(),
                if_true,
                if_false,
                (*this).hint,
            );
        } else {
            GraphAssembler::branch((*this).gasm as *mut GraphAssembler, (*this).cond.to_node_ptr(), if_true, if_false);
        }
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            if_true,
        );
        let then_result = function_2::<TNode<T>>::call(&raw const (*this).then_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto::<TNode<T>>((*this).gasm as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            if_false,
        );
        let else_result = function_2::<TNode<T>>::call(&raw const (*this).else_body);
        if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
            GraphAssembler::goto::<TNode<T>>((*this).gasm as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            &raw mut merge,
        );
        <GraphAssemblerLabel<1>>::phi_at::<T>(&raw mut merge, 0)
    }
}

impl<T: Copy, Cond: Copy> rt::Destroy for JSGraphAssemblerIfBuilder1<T, Cond>
where
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssemblerIfBuilder1<T, Cond>) {
        JSGraphAssemblerIfBuilder1::<T, Cond>::destroy(this)
    }
}

impl JSGraphAssembler {
    /// Constructs a JSGraphAssembler. If {schedule} is not null, the graph
    /// assembler will maintain the schedule as it updates blocks.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
        branch_semantics: BranchSemantics,
        node_changed_callback: *mut OptionalFn_20,
        mark_loop_exits: bool,
    ) {
        {
            rt::temp!(t, OptionalFn_20);
            OptionalFn_20::construct_copy_optional(t.p(), node_changed_callback);
            GraphAssembler::construct(
                this as *mut GraphAssembler,
                jsgraph as *mut MachineGraph,
                zone,
                branch_semantics,
                t.live(),
                mark_loop_exits,
            );
        }
        (*this).base.vptr = &raw const JS_GRAPH_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).broker = broker;
        (*this).jsgraph = jsgraph;
        (*this).to_number_operator = <SetOncePointer<Operator>>::new();
        CatchScope::outermost(&raw mut (*this).outermost_catch_scope, zone);
        (*this).catch_scope = &raw mut (*this).outermost_catch_scope;
        CatchScope::set_gasm(&raw mut (*this).outermost_catch_scope, this);
    }

    #[inline]
    pub unsafe fn load_field<T: Copy>(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode<HeapObject>,
    ) -> TNode<T> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::unchecked_cast(Self::load_field_node(this, access, object.to_node_ptr()))
    }

    #[inline]
    pub unsafe fn enter_machine_graph<U: Copy, T: Copy>(
        this: *mut Self,
        input: TNode<U>,
        use_info: UseInfo,
    ) -> TNode<T> {
        GraphAssembler::add_node::<T>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<U>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::enter_machine_graph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn exit_machine_graph<U: Copy, T: Copy>(
        this: *mut Self,
        input: TNode<U>,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode<T> {
        GraphAssembler::add_node::<T>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<U>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::exit_machine_graph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    output_representation,
                    output_type,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn select_if<T: Copy>(
        ret: *mut JSGraphAssemblerIfBuilder1<T, Boolean>,
        this: *mut Self,
        cond: TNode<Boolean>,
    ) where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        *ret = JSGraphAssemblerIfBuilder1::<T, Boolean>::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn machine_select_if<T: Copy>(
        ret: *mut JSGraphAssemblerIfBuilder1<T, Word32T>,
        this: *mut Self,
        cond: TNode<Word32T>,
    ) where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3,
    {
        *ret = JSGraphAssemblerIfBuilder1::<T, Word32T>::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn load_element(
        this: *mut Self,
        access: *const ElementAccess,
        object: TNode<HeapObject>,
        index: TNodeNumber,
    ) -> TNode<Object> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::unchecked_cast(Self::load_element_node(this, access, object.to_node_ptr(), index.to_node_ptr()))
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }

    #[inline]
    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    #[inline]
    pub unsafe fn catch_scope(this: *const Self) -> *mut CatchScope { (*this).catch_scope }

    #[inline]
    pub unsafe fn outermost_handler(this: *const Self) -> *mut Node { (*this).outermost_handler }

    /// TODO(jgruber): Currently, it's the responsibility of the developer to note
    /// which operations may throw and appropriately wrap these in a call to
    /// may_throw (see e.g. js_call3 and CallRuntime2). A more methodical approach
    /// would be good.
    #[inline]
    pub unsafe fn may_throw(this: *mut Self, body: *const function_2<TNode<Object>>) -> TNode<Object> {
        let result = function_2::<TNode<Object>>::call(body);
        if CatchScope::has_handler(Self::catch_scope(this)) {
            // The if_exception node is later merged into the outer graph.
            // Note: AddNode is intentionally not called since effect and control
            // should not be updated.
            let if_exception = TFGraph::new_node_control_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::if_exception(GraphAssembler::common(this as *const GraphAssembler)),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            );
            CatchScope::register_if_exception_node(Self::catch_scope(this), if_exception);
            // Control resumes here.
            GraphAssembler::add_node_2(
                this as *mut GraphAssembler,
                TFGraph::new_node_operator_control(
                    GraphAssembler::graph(this as *const GraphAssembler),
                    CommonOperatorBuilder::if_success(GraphAssembler::common(this as *const GraphAssembler)),
                    GraphAssembler::control(this as *const GraphAssembler),
                ),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn if_(ret: *mut IfBuilder0, this: *mut Self, cond: TNode<Boolean>) {
        *ret = IfBuilder0::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn if_not(ret: *mut IfBuilder0, this: *mut Self, cond: TNode<Boolean>) {
        *ret = IfBuilder0::new(this, cond, true);
    }

    #[inline]
    pub unsafe fn machine_select(
        this: *mut Self,
        cond: TNode<Word32T>,
        true_value: TNode<UintPtrT>,
        false_value: TNode<UintPtrT>,
        hint: BranchHint,
    ) -> TNode<UintPtrT> {
        TNode::<UintPtrT>::unchecked_cast(GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_uint_ptr_t(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::select(
                    GraphAssembler::common(this as *const GraphAssembler),
                    WordT::MACHINE_REPRESENTATION,
                    hint,
                    BranchSemantics::Machine,
                ),
                cond,
                true_value,
                false_value,
            ),
        ))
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
    unsafe fn destroy(this: *mut JSGraphAssembler) { JSGraphAssembler::destroy(this) }
}

pub static JS_GRAPH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<JSGraphAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSGraphAssemblerVtable {
        destroy: JSGraphAssembler::destroy,
        delete: |p0| unsafe {
            JSGraphAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        simplified: JSGraphAssembler::simplified,
    },
},));

pub type JSGraphAssemblerIfBuilder1Boolean = JSGraphAssemblerIfBuilder1<Union<Smi, HeapNumber>, Boolean>;

pub type JSGraphAssemblerIfBuilder1Word32T = JSGraphAssemblerIfBuilder1<Union<Smi, HeapNumber>, Word32T>;

// For TNode types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInlineReduction {
    pub gasm: *mut GraphAssembler,
}

impl BlockInlineReduction {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { gasm };
        (*this.gasm).inline_reductions_blocked = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).gasm).inline_reductions_blocked = false; }
}

impl rt::Destroy for BlockInlineReduction {
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockInlineReduction) { BlockInlineReduction::destroy(this) }
}

impl GraphAssembler {
    /// Constructs a GraphAssembler. If {schedule} is not null, the graph assembler
    /// will maintain the schedule as it updates blocks.
    pub unsafe fn construct(
        this: *mut Self,
        mcgraph: *mut MachineGraph,
        zone: *mut Zone,
        default_branch_semantics: BranchSemantics,
        node_changed_callback: *mut OptionalFn_20,
        mark_loop_exits: bool,
    ) {
        (*this).vptr = &raw const GRAPH_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).temp_zone = zone;
        (*this).mcgraph = mcgraph;
        (*this).default_branch_semantics = default_branch_semantics;
        (*this).effect = std::ptr::null_mut::<Node>();
        (*this).control = std::ptr::null_mut::<Node>();
        OptionalFn_20::construct_copy_optional(&raw mut (*this).node_changed_callback, node_changed_callback);
        (*this).inline_reducers = ZoneVector::<*mut Reducer>::new(zone);
        (*this).inline_reductions_blocked = false;
        (*this).loop_nesting_level = 0;
        (*this).loop_headers = ZoneVector::<*mut *mut Node>::new(zone);
        (*this).mark_loop_exits = mark_loop_exits;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const GRAPH_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        OptionalFn_20::destroy(&raw mut (*this).node_changed_callback);
    }

    /// Value creation.
    pub unsafe fn int_ptr_constant(this: *mut Self, value: isize) -> *mut Node {
        Self::add_cloned_node(this, MachineGraph::int_ptr_constant(Self::mcgraph(this), value))
    }

    pub unsafe fn uint_ptr_constant(this: *mut Self, value: usize) -> TNode<UintPtrT> {
        TNode::unchecked_cast(MachineGraph::uint_ptr_constant(Self::mcgraph(this), value))
    }

    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *mut Node {
        Self::add_cloned_node(this, MachineGraph::int32_constant(Self::mcgraph(this), value))
    }

    pub unsafe fn uint32_constant(this: *mut Self, value: u32) -> TNode<Uint32T> {
        TNode::unchecked_cast(MachineGraph::uint32_constant(Self::mcgraph(this), value))
    }

    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> *mut Node {
        Self::add_cloned_node(this, MachineGraph::int64_constant(Self::mcgraph(this), value))
    }

    pub unsafe fn uint64_constant(this: *mut Self, value: usize) -> *mut Node {
        Self::add_cloned_node(this, MachineGraph::uint64_constant(Self::mcgraph(this), value))
    }

    pub unsafe fn unique_int_ptr_constant(this: *mut Self, value: isize) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_2(
                Self::graph(this),
                if MachineOperatorBuilder::is64(Self::machine(this)) {
                    CommonOperatorBuilder::int64_constant(Self::common(this), value)
                } else {
                    CommonOperatorBuilder::int32_constant(Self::common(this), value as i32)
                },
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn smi_constant(this: *mut Self, value: i32) -> TNode<Smi> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::smi_constant(Self::jsgraph(this), value),
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> *mut Node {
        Self::add_cloned_node(this, MachineGraph::float64_constant(Self::mcgraph(this), value))
    }
}

impl JSGraphAssembler {
    pub unsafe fn heap_constant(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::heap_constant_no_hole(Self::jsgraph(this), object),
        ))
    }

    pub unsafe fn constant(this: *mut Self, ref_: ObjectRef) -> TNode<Object> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), ref_, Self::broker(this)),
        ))
    }

    pub unsafe fn number_constant(this: *mut Self, value: f64) -> TNodeNumber {
        TNodeNumber::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::constant_no_hole(Self::jsgraph(this), value),
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn external_constant(this: *mut Self, ref_: ExternalReference) -> *mut Node {
        Self::add_cloned_node(this, MachineGraph::external_constant(Self::mcgraph(this), ref_))
    }

    pub unsafe fn isolate_field(this: *mut Self, id: IsolateFieldId) -> *mut Node {
        Self::external_constant(this, ExternalReference::create(id))
    }

    pub unsafe fn parameter(this: *mut Self, index: i32) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::parameter(Self::common(this), index, std::ptr::null::<i8>()),
                TFGraph::start(Self::graph(this)),
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn c_entry_stub_constant(this: *mut Self, result_size: i32) -> *mut Node {
        GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::c_entry_stub_constant(Self::jsgraph(this), result_size, ArgvMode::Stack, false),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn load_frame_pointer(this: *mut Self) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_2(Self::graph(this), MachineOperatorBuilder::load_frame_pointer(Self::machine(this))),
        )
    }

    pub unsafe fn load_root_register(this: *mut Self) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_2(Self::graph(this), MachineOperatorBuilder::load_root_register(Self::machine(this))),
        )
    }

    pub unsafe fn load_stack_pointer(this: *mut Self) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_effect(
                Self::graph(this),
                MachineOperatorBuilder::load_stack_pointer(Self::machine(this)),
                Self::effect(this),
            ),
        )
    }

    pub unsafe fn set_stack_pointer(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_node_operator(
                Self::graph(this),
                MachineOperatorBuilder::set_stack_pointer(Self::machine(this)),
                node,
                Self::effect(this),
            ),
        )
    }

    pub unsafe fn load_heap_number_value(this: *mut Self, heap_number: *mut Node) -> *mut Node {
        Self::load(
            this,
            MachineType::Float64(),
            heap_number,
            Self::int_ptr_constant(this, (offset_of!(HeapNumber, value) - HEAP_OBJECT_TAG as usize) as isize),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn allocate_in_old_generation_stub_constant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::allocate_in_old_generation_stub_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn allocate_in_young_generation_stub_constant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::allocate_in_young_generation_stub_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn bigint_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::bigint_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn boolean_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::boolean_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn context_cell_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::context_cell_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn empty_string_constant(this: *mut Self) -> TNode<String> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::empty_string_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn external_object_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::external_object_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn false_constant(this: *mut Self) -> TNode<Boolean> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn fixed_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::fixed_array_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn fixed_double_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::fixed_double_array_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn heap_number_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::heap_number_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn minus_one_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::minus_one_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn nan_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn no_context_constant(this: *mut Self) -> TNode<Object> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::no_context_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn null_constant(this: *mut Self) -> TNode<Null> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn one_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::one_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn plain_primitive_to_number_builtin_constant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::plain_primitive_to_number_builtin_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn the_hole_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::the_hole_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn to_number_builtin_constant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::to_number_builtin_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn true_constant(this: *mut Self) -> TNode<Boolean> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn undefined_constant(this: *mut Self) -> TNode<Undefined> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn wasm_allocate_in_old_generation_stub_constant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::wasm_allocate_in_old_generation_stub_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn wasm_allocate_in_young_generation_stub_constant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::wasm_allocate_in_young_generation_stub_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn weak_fixed_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::weak_fixed_array_map_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn zero_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(GraphAssembler::add_cloned_node(
            this as *mut GraphAssembler,
            JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
        ))
    }

    pub unsafe fn is_allocate_in_old_generation_stub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_instruction_stream(Self::allocate_in_old_generation_stub_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_allocate_in_young_generation_stub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_instruction_stream(Self::allocate_in_young_generation_stub_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_bigint_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_map(Self::bigint_map_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_boolean_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_map(Self::boolean_map_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_context_cell_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_map(Self::context_cell_map_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_empty_string(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_string(Self::empty_string_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_external_object_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_map(Self::external_object_map_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_false(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_boolean(Self::false_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_fixed_array_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_map(Self::fixed_array_map_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_fixed_double_array_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_map(Self::fixed_double_array_map_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_heap_number_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_map(Self::heap_number_map_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_minus_one(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_number(Self::minus_one_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_nan(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_number(Self::nan_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_no_context(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(Self::reference_equal(this, value, Self::no_context_constant(this)).to_node_ptr())
    }

    pub unsafe fn is_null(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_null(Self::null_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_one(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_number(Self::one_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_plain_primitive_to_number_builtin(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_instruction_stream(Self::plain_primitive_to_number_builtin_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_the_hole(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_hole(Self::the_hole_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_to_number_builtin(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_instruction_stream(Self::to_number_builtin_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_true(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_boolean(Self::true_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_undefined(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_undefined(Self::undefined_constant(this)))
                .to_node_ptr(),
        )
    }

    pub unsafe fn is_wasm_allocate_in_old_generation_stub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_instruction_stream(Self::wasm_allocate_in_old_generation_stub_constant(
                    this,
                )),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_wasm_allocate_in_young_generation_stub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_instruction_stream(Self::wasm_allocate_in_young_generation_stub_constant(
                    this,
                )),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_weak_fixed_array_map(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(
                this,
                value,
                TNode::<Object>::from_t_node_map(Self::weak_fixed_array_map_constant(this)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn is_zero(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::unchecked_cast(
            Self::reference_equal(this, value, TNode::<Object>::from_t_node_number(Self::zero_constant(this)))
                .to_node_ptr(),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn bitcast_float32_to_int32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_float32_to_int32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn bitcast_float64_to_int64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_float64_to_int64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn bitcast_int32_to_float32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_int32_to_float32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn bitcast_int64_to_float64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_int64_to_float64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_float32_to_float64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_float32_to_float64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_float64_to_int32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_float64_to_int32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_float64_to_int64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_float64_to_int64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_float64_to_uint32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_float64_to_uint32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_float64_to_uint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_float64_to_uint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_int32_to_float64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_int32_to_float64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_int32_to_int64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_int32_to_int64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_int64_to_float64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_int64_to_float64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_uint32_to_float64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn change_uint32_to_uint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::change_uint32_to_uint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn float64_abs(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_abs(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn float64_extract_high_word32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_extract_high_word32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn float64_extract_low_word32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_extract_low_word32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn float64_silence_nan(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_silence_nan(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn round_float64_to_int32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::round_float64_to_int32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn round_int32_to_float32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::round_int32_to_float32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn truncate_float64_to_float32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn truncate_float64_to_word32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn truncate_int64_to_int32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn try_truncate_float64_to_int32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::try_truncate_float64_to_int32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn try_truncate_float64_to_int64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::try_truncate_float64_to_int64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn try_truncate_float64_to_uint32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::try_truncate_float64_to_uint32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn try_truncate_float64_to_uint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::try_truncate_float64_to_uint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn word32_reverse_bytes(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_reverse_bytes(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn word64_reverse_bytes(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_reverse_bytes(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn float64_add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_div(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_insert_high_word32(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_insert_high_word32(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_insert_low_word32(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_insert_low_word32(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_less_than(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_less_than_or_equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_less_than_or_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_max(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_max(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_min(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_min(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_mod(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn float64_sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int32_add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int32_less_than(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_less_than(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int32_less_than_or_equal(
        this: *mut Self,
        left: SloppyTNode<Int32T>,
        right: SloppyTNode<Int32T>,
    ) -> TNode<BoolT> {
        Self::add_node::<BoolT>(
            this,
            TFGraph::new_node_sloppy_t_node::<Int32T>(
                Self::graph(this),
                MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int32_mul(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_mul(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int32_sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int64_add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int64_sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int_add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int_add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int_less_than(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int_less_than(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int_mul(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int_mul(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn int_sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::int_sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn uint32_less_than(
        this: *mut Self,
        left: SloppyTNode<Uint32T>,
        right: SloppyTNode<Uint32T>,
    ) -> TNode<BoolT> {
        Self::add_node::<BoolT>(
            this,
            TFGraph::new_node_sloppy_t_node::<Uint32T>(
                Self::graph(this),
                MachineOperatorBuilder::uint32_less_than(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn uint32_less_than_or_equal(
        this: *mut Self,
        left: SloppyTNode<Uint32T>,
        right: SloppyTNode<Uint32T>,
    ) -> TNode<BoolT> {
        Self::add_node::<BoolT>(
            this,
            TFGraph::new_node_sloppy_t_node::<Uint32T>(
                Self::graph(this),
                MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn uint64_less_than(
        this: *mut Self,
        left: SloppyTNode<Uint64T>,
        right: SloppyTNode<Uint64T>,
    ) -> TNode<BoolT> {
        Self::add_node::<BoolT>(
            this,
            TFGraph::new_node_sloppy_t_node::<Uint64T>(
                Self::graph(this),
                MachineOperatorBuilder::uint64_less_than(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn uint64_less_than_or_equal(
        this: *mut Self,
        left: SloppyTNode<Uint64T>,
        right: SloppyTNode<Uint64T>,
    ) -> TNode<BoolT> {
        Self::add_node::<BoolT>(
            this,
            TFGraph::new_node_sloppy_t_node::<Uint64T>(
                Self::graph(this),
                MachineOperatorBuilder::uint64_less_than_or_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn uint_less_than(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::uint_less_than(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_and(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::add_node::<Word32T>(
            this,
            TFGraph::new_node_sloppy_t_node::<Word32T>(
                Self::graph(this),
                MachineOperatorBuilder::word32_and(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_equal(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<BoolT> {
        Self::add_node::<BoolT>(
            this,
            TFGraph::new_node_sloppy_t_node::<Word32T>(
                Self::graph(this),
                MachineOperatorBuilder::word32_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_or(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::add_node::<Word32T>(
            this,
            TFGraph::new_node_sloppy_t_node::<Word32T>(
                Self::graph(this),
                MachineOperatorBuilder::word32_or(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_sar(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_sar(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_sar_shift_out_zeros(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_shl(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_shl(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_shr(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::add_node::<Word32T>(
            this,
            TFGraph::new_node_sloppy_t_node::<Word32T>(
                Self::graph(this),
                MachineOperatorBuilder::word32_shr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word32_xor(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_xor(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_and(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_and(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_or(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_or(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_sar(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_sar(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_sar_shift_out_zeros(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_sar_shift_out_zeros(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_shl(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_shl(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_shr(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_shr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word64_xor(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word64_xor(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_and(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_and(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_or(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_or(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_sar(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_sar(Self::machine(this), ShiftKind::Normal),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_sar_shift_out_zeros(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_sar_shift_out_zeros(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_shl(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_shl(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_shr(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_shr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn word_xor(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_xor(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn uint_ptr_less_than(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<BoolT> {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::uint64_less_than(
                this,
                SloppyTNode::<Uint64T>::from_t_node(TNode::<Uint64T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::<Uint64T>::from_t_node(TNode::<Uint64T>::unchecked_cast(right.to_node_ptr())),
            )
        } else {
            Self::uint32_less_than(
                this,
                SloppyTNode::<Uint32T>::from_t_node(TNode::<Uint32T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::<Uint32T>::from_t_node(TNode::<Uint32T>::unchecked_cast(right.to_node_ptr())),
            )
        }
    }

    pub unsafe fn uint_ptr_less_than_or_equal(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<UintPtrT>,
    ) -> TNode<BoolT> {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::uint64_less_than_or_equal(
                this,
                SloppyTNode::<Uint64T>::from_t_node(TNode::<Uint64T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::<Uint64T>::from_t_node(TNode::<Uint64T>::unchecked_cast(right.to_node_ptr())),
            )
        } else {
            Self::uint32_less_than_or_equal(
                this,
                SloppyTNode::<Uint32T>::from_t_node(TNode::<Uint32T>::unchecked_cast(left.to_node_ptr())),
                SloppyTNode::<Uint32T>::from_t_node(TNode::<Uint32T>::unchecked_cast(right.to_node_ptr())),
            )
        }
    }

    pub unsafe fn uint_ptr_add(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(Self::int64_add(this, left.to_node_ptr(), right.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(Self::int32_add(this, left.to_node_ptr(), right.to_node_ptr()))
        }
    }

    pub unsafe fn uint_ptr_sub(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(Self::int64_sub(this, left.to_node_ptr(), right.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(Self::int32_sub(this, left.to_node_ptr(), right.to_node_ptr()))
        }
    }

    pub unsafe fn uint_ptr_div(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(Self::uint64_div(this, left.to_node_ptr(), right.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(Self::uint32_div(this, left.to_node_ptr(), right.to_node_ptr()))
        }
    }

    pub unsafe fn change_uint32_to_uint_ptr(this: *mut Self, value: SloppyTNode<Uint32T>) -> TNode<UintPtrT> {
        if SYSTEM_POINTER_SIZE == 8 {
            TNode::<UintPtrT>::unchecked_cast(Self::change_uint32_to_uint64(this, value.base.to_node_ptr()))
        } else {
            TNode::<UintPtrT>::unchecked_cast(value.base.to_node_ptr())
        }
    }

    pub unsafe fn int32_add_with_overflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_add_with_overflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int32_div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int32_mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int32_mul_with_overflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_mul_with_overflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int32_sub_with_overflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int32_sub_with_overflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int64_add_with_overflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_add_with_overflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int64_div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int64_mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int64_mul_with_overflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_mul_with_overflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int64_sub_with_overflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::int64_sub_with_overflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn uint32_div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::uint32_div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn uint32_mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::uint32_mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn uint64_div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::uint64_div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn uint64_mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                MachineOperatorBuilder::uint64_mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn int_ptr_equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::word_equal(this, left, right)
    }

    pub unsafe fn tagged_equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::word32_equal(this, SloppyTNode::<Word32T>::new(left), SloppyTNode::<Word32T>::new(right)).to_node_ptr()
    }

    pub unsafe fn smi_sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::change_uint32_to_uint64(this, Self::int32_sub(this, left, right))
    }

    pub unsafe fn smi_less_than(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::int32_less_than(this, left, right)
    }

    pub unsafe fn float64_round_down(this: *mut Self, value: *mut Node) -> *mut Node {
        check!(
            MachineOperatorBuilder::float64_round_down(Self::machine(this)).is_supported(),
            c"machine()->Float64RoundDown().IsSupported()"
        );
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_round_down(Self::machine(this)).op(),
                value,
            ),
        )
    }

    pub unsafe fn float64_round_truncate(this: *mut Self, value: *mut Node) -> *mut Node {
        check!(
            MachineOperatorBuilder::float64_round_truncate(Self::machine(this)).is_supported(),
            c"machine()->Float64RoundTruncate().IsSupported()"
        );
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_round_truncate(Self::machine(this)).op(),
                value,
            ),
        )
    }

    pub unsafe fn truncate_float64_to_int64(this: *mut Self, value: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::truncate_float64_to_int64(Self::machine(this), kind),
                value,
            ),
        )
    }

    pub unsafe fn projection(this: *mut Self, index: i32, value: *mut Node, ctrl: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::projection(Self::common(this), index as usize),
                value,
                if !ctrl.is_null() { ctrl } else { Self::control(this).base.to_node_ptr() },
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn allocate(this: *mut Self, allocation: AllocationType, size: *mut Node) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::allocate_raw(Self::simplified(this), Type::any(), allocation),
                size,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn load_map(this: *mut Self, object: TNode<HeapObject>) -> TNode<Map> {
        TNode::unchecked_cast(Self::load_field_node(
            this,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            object.to_node_ptr(),
        ))
    }

    pub unsafe fn load_field_node(this: *mut Self, access: *const FieldAccess, object: *mut Node) -> *mut Node {
        let value = GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), access),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
        value
    }

    pub unsafe fn load_elements_kind(this: *mut Self, map: TNode<Map>) -> TNode<Uint32T> {
        let bit_field2 = Self::enter_machine_graph::<Uint8T, Uint8T>(
            this,
            Self::load_field::<Uint8T>(
                this,
                &AccessBuilder::for_map_bit_field2(),
                TNode::<HeapObject>::from_t_node_map(map),
            ),
            UseInfo::truncating_word32(),
        );
        TNode::unchecked_cast(
            GraphAssembler::word32_shr(
                this as *mut GraphAssembler,
                SloppyTNode::<Word32T>::from_t_node(TNode::<Word32T>::unchecked_cast(bit_field2.to_node_ptr())),
                SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                    this as *mut GraphAssembler,
                    BIT_FIELD_SHIFT_2 as u32,
                )),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn load_element_node(
        this: *mut Self,
        access: *const ElementAccess,
        object: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        let value = GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::load_element(Self::simplified(this), access),
                object,
                index,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
        value
    }

    pub unsafe fn store_field(
        this: *mut Self,
        access: *const FieldAccess,
        object: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::store_field(Self::simplified(this), access, true),
                object,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn clear_pending_message(this: *mut Self) -> *mut Node {
        let pending_message =
            GraphAssembler::isolate_field(this as *mut GraphAssembler, IsolateFieldId::PendingMessage);
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_hole(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::store_message(Self::simplified(this)),
                pending_message,
                JSGraph::the_hole_constant(Self::jsgraph(this)),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn load_map(this: *mut Self, object: *mut Node) -> TNode<Map> {
        let map_word = Self::load_i32(
            this,
            MachineType::TaggedPointer(),
            object,
            offset_of!(HeapObject, map) as i32 - HEAP_OBJECT_TAG,
        );
        TNode::unchecked_cast(map_word)
    }
}

impl JSGraphAssembler {
    pub unsafe fn store_element(
        this: *mut Self,
        access: *const ElementAccess,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_node_effect_2(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::store_element(Self::simplified(this), access),
                object,
                index,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn transition_and_store_element(
        this: *mut Self,
        double_map: MapRef,
        fast_map: MapRef,
        object: TNode<HeapObject>,
        index: TNodeNumber,
        value: TNode<Object>,
    ) {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_number::<HeapObject, Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::transition_and_store_element(Self::simplified(this), double_map, fast_map),
                object,
                index,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn string_length(this: *mut Self, string: TNode<String>) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<String>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
                string,
            ),
        )
    }

    pub unsafe fn reference_equal(this: *mut Self, lhs: TNode<Object>, rhs: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_equal(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_min(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_min(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_max(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_add(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_subtract(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_less_than(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_less_than_or_equal(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_shift_right_logical(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_shift_right_logical(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_bitwise_and(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn number_bitwise_or(this: *mut Self, lhs: TNodeNumber, rhs: TNodeNumber) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_bitwise_or(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn string_substring(
        this: *mut Self,
        string: TNode<String>,
        from: TNodeNumber,
        to: TNodeNumber,
    ) -> TNode<String> {
        GraphAssembler::add_node::<String>(
            this as *mut GraphAssembler,
            TFGraph::new_node_number::<String, Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::string_substring(Self::simplified(this)),
                string,
                from,
                to,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn object_is_callable(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::object_is_callable(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn object_is_smi(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn object_is_undetectable(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::object_is_undetectable(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn boolean_not(this: *mut Self, cond: *mut Node) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_node(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                cond,
            ),
        )
    }

    pub unsafe fn check_smi(this: *mut Self, value: *mut Node, feedback: *const FeedbackSource) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_smi(Self::simplified(this), feedback),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_number_fits_int32(
        this: *mut Self,
        value: *mut Node,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_number_fits_int32(Self::simplified(this), feedback),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_number(this: *mut Self, value: *mut Node, feedback: *const FeedbackSource) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_number(Self::simplified(this), feedback),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_if(
        this: *mut Self,
        cond: *mut Node,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_if(Self::simplified(this), reason, feedback),
                cond,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn assert(
        this: *mut Self,
        cond: *mut Node,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::assert(
                    GraphAssembler::common(this as *const GraphAssembler),
                    BranchSemantics::JS,
                    condition_string,
                    file,
                    line,
                ),
                cond,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn assert_word32_t(
        this: *mut Self,
        cond: TNode<Word32T>,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<Word32T>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::assert(
                    GraphAssembler::common(this as *const GraphAssembler),
                    BranchSemantics::Machine,
                    condition_string,
                    file,
                    line,
                ),
                cond,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn detach_context_cell(
        this: *mut Self,
        context: TNode<Object>,
        new_value: TNode<Object>,
        index: i32,
        frame_state: FrameState,
    ) {
        GraphAssembler::add_node::<Object>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_object::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::detach_context_cell(Self::javascript(this), index),
                context,
                new_value,
                Self::no_context_constant(this),
                frame_state.base.base.to_node_ptr(),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn number_is_float64_hole(this: *mut Self, value: TNodeNumber) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_is_float64_hole(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn to_boolean(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::add_node::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn convert_tagged_hole_to_undefined(this: *mut Self, value: TNode<Object>) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::convert_tagged_hole_to_undefined(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn maybe_grow_fast_elements(
        this: *mut Self,
        kind: ElementsKind,
        feedback: *const FeedbackSource,
        array: TNode<JSArray>,
        elements: TNode<FixedArrayBase>,
        index_needed: TNodeNumber,
        old_length: TNodeNumber,
    ) -> TNode<FixedArrayBase> {
        let mode: GrowFastElementsMode = if is_double_elements_kind(kind) {
            GrowFastElementsMode::DoubleElements
        } else {
            GrowFastElementsMode::SmiOrObjectElements
        };
        GraphAssembler::add_node::<FixedArrayBase>(
            this as *mut GraphAssembler,
            TFGraph::new_node_fixed_array_base(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::maybe_grow_fast_elements(Self::simplified(this), mode, feedback),
                array,
                elements,
                index_needed,
                old_length,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn double_array_max(this: *mut Self, array: TNode<JSArray>) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<JSArray>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::double_array_max(Self::simplified(this)),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn double_array_min(this: *mut Self, array: TNode<JSArray>) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<JSArray>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::double_array_min(Self::simplified(this)),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn string_char_code_at(this: *mut Self, string: TNode<String>, position: TNodeNumber) -> *mut Node {
        GraphAssembler::add_node_2(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_effect::<String, Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::string_char_code_at(Self::simplified(this)),
                string,
                position,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn string_from_single_char_code(this: *mut Self, code: TNodeNumber) -> TNode<String> {
        GraphAssembler::add_node::<String>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::string_from_single_char_code(Self::simplified(this)),
                code,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder {
    pub assembler: *mut JSGraphAssembler,
    pub instance_type: InstanceType,
    pub candidates: SetElementsKind,
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetElementsKind::destroy_2(&raw mut (*this).candidates); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        assembler: *mut JSGraphAssembler,
        instance_type: InstanceType,
        candidates: *mut SetElementsKind,
    ) {
        (*this).assembler = assembler;
        (*this).instance_type = instance_type;
        SetElementsKind::construct_move(&raw mut (*this).candidates, candidates);
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
    }

    #[inline]
    pub unsafe fn maybe_rab_gsab(this: *const Self) -> bool {
        if SetElementsKind::empty(&raw const (*this).candidates) {
            return true;
        }
        !all_of::<MaybeRabGsabClosure>(&raw const (*this).candidates, &MaybeRabGsabClosure { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeRabGsabClosure {
    pub _empty: u8,
}

impl MaybeRabGsabClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: ElementsKind) -> bool { !is_rab_gsab_typed_array_elements_kind(e) }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn try_compute_static_element_shift(this: *mut Self) -> optional<i32> {
        if (*this).instance_type == instance_types::JS_DATA_VIEW_TYPE {
            return optional::from_v(0);
        }
        if SetElementsKind::empty(&raw const (*this).candidates) {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        let shift = elements_kind_to_shift_size(*TreeConstIteratorElementsKind::deref::<ElementsKind>(
            &SetElementsKind::begin_2(&raw mut (*this).candidates),
        ));
        if !all_of::<TryComputeStaticElementShiftClosure>(
            &raw const (*this).candidates,
            &TryComputeStaticElementShiftClosure { shift },
        ) {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v(shift)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryComputeStaticElementShiftClosure {
    pub shift: i32,
}

impl TryComputeStaticElementShiftClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: ElementsKind) -> bool { elements_kind_to_shift_size(e) == (*this).shift }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn try_compute_static_element_size(this: *mut Self) -> optional<i32> {
        if (*this).instance_type == instance_types::JS_DATA_VIEW_TYPE {
            return optional::from_v(1);
        }
        if SetElementsKind::empty(&raw const (*this).candidates) {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        let size = elements_kind_to_byte_size(*TreeConstIteratorElementsKind::deref::<ElementsKind>(
            &SetElementsKind::begin_2(&raw mut (*this).candidates),
        ));
        if !all_of::<TryComputeStaticElementSizeClosure>(
            &raw const (*this).candidates,
            &TryComputeStaticElementSizeClosure { size },
        ) {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v(size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryComputeStaticElementSizeClosure {
    pub size: i32,
}

impl TryComputeStaticElementSizeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: ElementsKind) -> bool { elements_kind_to_byte_size(e) == (*this).size }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_length(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
        mut context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = (*this).assembler;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let mut gsab_fixed_or_normal =
            ArrayBufferViewAccessBuilderBuildLengthClosure { this_: this, view: &raw mut view, a };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // load from the view.
        if !Self::maybe_rab_gsab(this) {
            return ArrayBufferViewAccessBuilderBuildLengthClosure::call(&raw const gsab_fixed_or_normal);
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::enter_machine_graph::<Word32T, Word32T>(
            a,
            JSGraphAssembler::load_field::<Word32T>(
                a,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsLengthTracking as u32,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsBackedByRab as u32,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::load_field::<HeapObject>(
            a,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Compute the element size.
        let mut size_opt = Self::try_compute_static_element_size(this);
        let mut element_size: TNode<Uint32T> = if size_opt.to_bool() {
            GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                *optional::<i32>::deref_mut(&raw mut size_opt) as u32,
            )
        } else {
            let typed_array_map = JSGraphAssembler::load_field::<Map>(
                a,
                &AccessBuilder::for_map(
                    WriteBarrierKind::NoWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            );
            let elements_kind = JSGraphAssembler::load_elements_kind(a, typed_array_map);
            JSGraphAssembler::lookup_byte_size_for_elements_kind(a, elements_kind)
        };
        // 2) Fixed length backed by RAB (can go oob once constructed)
        let mut rab_fixed = ArrayBufferViewAccessBuilderBuildLengthClosure_2 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            element_size: &raw mut element_size,
        };
        // 3) Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let mut rab_tracking = ArrayBufferViewAccessBuilderBuildLengthClosure_3 {
            this_: this,
            buffer: &raw mut buffer,
            view: &raw mut view,
            a,
            element_size: &raw mut element_size,
        };
        // 4) Length-tracking backed by GSAB (BackingStore stores the length)
        let mut gsab_tracking = ArrayBufferViewAccessBuilderBuildLengthClosure_4 {
            a,
            buffer: &raw mut buffer,
            context: &raw mut context,
            this_: this,
            view: &raw mut view,
            element_size: &raw mut element_size,
        };
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), a, length_tracking_bit);
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_7>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_7 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_tracking: &raw mut rab_tracking,
                                gsab_tracking: &raw mut gsab_tracking,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_8>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_8 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_fixed: &raw mut rab_fixed,
                                gsab_fixed_or_normal: &raw mut gsab_fixed_or_normal,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let mut size_opt = ArrayBufferViewAccessBuilder::try_compute_static_element_size((*this).this_);
        if size_opt.to_bool() {
            GraphAssembler::uint_ptr_div(
                (*this).a as *mut GraphAssembler,
                byte_length,
                GraphAssembler::uint_ptr_constant(
                    (*this).a as *mut GraphAssembler,
                    *optional::<i32>::deref_mut(&raw mut size_opt) as usize,
                ),
            )
        } else {
            let typed_array_map = JSGraphAssembler::load_field::<Map>(
                (*this).a,
                &AccessBuilder::for_map(
                    WriteBarrierKind::NoWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            );
            let elements_kind = JSGraphAssembler::load_elements_kind((*this).a, typed_array_map);
            let element_size = JSGraphAssembler::lookup_byte_size_for_elements_kind((*this).a, elements_kind);
            GraphAssembler::uint_ptr_div(
                (*this).a as *mut GraphAssembler,
                byte_length,
                GraphAssembler::change_uint32_to_uint_ptr(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Uint32T>::from_t_node(element_size),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_2 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let byte_length: TNode<UintPtrT> = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                TNode::<Word32T>::from_t_node(GraphAssembler::uint_ptr_less_than_or_equal(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::uint_ptr_add((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_9>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_9 {
                                unchecked_byte_length: &raw mut unchecked_byte_length,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_10>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_10 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            )
        };
        GraphAssembler::uint_ptr_div(
            (*this).a as *mut GraphAssembler,
            byte_length,
            GraphAssembler::change_uint32_to_uint_ptr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::from_t_node(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_9 {
    pub unchecked_byte_length: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> { *(*this).unchecked_byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_10 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::uint_ptr_constant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_3 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub buffer: *mut TNode<HeapObject>,
    pub view: *mut TNode<JSArrayBufferView>,
    pub a: *mut JSGraphAssembler,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::expect_true(JSGraphAssemblerIfBuilder1::<
                    UintPtrT,
                    Word32T,
                >::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_5>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_5 {
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                                element_size: (*this).element_size,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_11>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_11 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_5 {
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        // length = floor((byte_length - byte_offset) / element_size)
        GraphAssembler::uint_ptr_div(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::uint_ptr_sub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
            GraphAssembler::change_uint32_to_uint_ptr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::from_t_node(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_11 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::uint_ptr_constant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_4 {
    pub a: *mut JSGraphAssembler,
    pub buffer: *mut TNode<HeapObject>,
    pub context: *mut TNode<Context>,
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let temp = TNodeNumber::unchecked_cast(
            GraphAssembler::type_guard::<Object>(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::get()).js_array_buffer_view_byte_length_type,
                JSGraphAssembler::js_call_runtime1(
                    (*this).a,
                    FunctionId::GrowableSharedArrayBufferByteLength,
                    TNode::<Object>::from_t_node_heap_object(*(*this).buffer),
                    *(*this).context,
                    optional::<FrameState>::from_nullopt_t(NULLOPT),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
                ),
            )
            .to_node_ptr(),
        );
        let mut byte_length =
            JSGraphAssembler::enter_machine_graph::<Union<Smi, HeapNumber>, UintPtrT>((*this).a, temp, UseInfo::word());
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::expect_true(JSGraphAssemblerIfBuilder1::<
                    UintPtrT,
                    Word32T,
                >::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_6>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_6 {
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                                element_size: (*this).element_size,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_12>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildLengthClosure_12 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_6 {
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        // length = floor((byte_length - byte_offset) / element_size)
        GraphAssembler::uint_ptr_div(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::uint_ptr_sub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
            GraphAssembler::change_uint32_to_uint_ptr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::from_t_node(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_12 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::uint_ptr_constant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_7 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub rab_tracking: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3,
    pub gsab_tracking: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<TNode<UintPtrT>>);
        rt::temp!(t_3, function_2<TNode<UintPtrT>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_3>(
                        t_2.p(),
                        *(*this).rab_tracking,
                    );
                    t_2.live()
                }),
                {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_4>(
                        t_3.p(),
                        *(*this).gsab_tracking,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildLengthClosure_8 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub rab_fixed: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2,
    pub gsab_fixed_or_normal: *mut ArrayBufferViewAccessBuilderBuildLengthClosure,
}

impl ArrayBufferViewAccessBuilderBuildLengthClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<TNode<UintPtrT>>);
        rt::temp!(t_3, function_2<TNode<UintPtrT>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure_2>(
                        t_2.p(),
                        *(*this).rab_fixed,
                    );
                    t_2.live()
                }),
                {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildLengthClosure>(
                        t_3.p(),
                        *(*this).gsab_fixed_or_normal,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_byte_length(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
        mut context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = (*this).assembler;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let mut gsab_fixed_or_normal =
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_8 { this_: this, view: &raw mut view };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // use load from the view.
        if !Self::maybe_rab_gsab(this) {
            return ArrayBufferViewAccessBuilderBuildByteLengthClosure_8::call(&raw const gsab_fixed_or_normal);
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::enter_machine_graph::<Word32T, Word32T>(
            a,
            JSGraphAssembler::load_field::<Word32T>(
                a,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let length_tracking_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsLengthTracking as u32,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsBackedByRab as u32,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::load_field::<HeapObject>(
            a,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Case 2: Fixed length backed by RAB (can go oob once constructed)
        let mut rab_fixed = ArrayBufferViewAccessBuilderBuildByteLengthClosure {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
        };
        let mut round_down_to_element_size =
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_13 { this_: this, a, view: &raw mut view };
        // Case 3: Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let mut rab_tracking = ArrayBufferViewAccessBuilderBuildByteLengthClosure_2 {
            this_: this,
            buffer: &raw mut buffer,
            view: &raw mut view,
            a,
            round_down_to_element_size: &raw mut round_down_to_element_size,
        };
        // Case 4: Length-tracking backed by GSAB (BackingStore stores the length)
        let mut gsab_tracking = ArrayBufferViewAccessBuilderBuildByteLengthClosure_3 {
            a,
            buffer: &raw mut buffer,
            context: &raw mut context,
            this_: this,
            view: &raw mut view,
            round_down_to_element_size: &raw mut round_down_to_element_size,
        };
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), a, length_tracking_bit);
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_6 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_tracking: &raw mut rab_tracking,
                                gsab_tracking: &raw mut gsab_tracking,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_7 {
                                a,
                                backed_by_rab_bit: &raw mut backed_by_rab_bit,
                                rab_fixed: &raw mut rab_fixed,
                                gsab_fixed_or_normal: &raw mut gsab_fixed_or_normal,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_8 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                TNode::<Word32T>::from_t_node(GraphAssembler::uint_ptr_less_than_or_equal(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::uint_ptr_add((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_9>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_9 {
                                unchecked_byte_length: &raw mut unchecked_byte_length,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_10>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_10 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_9 {
    pub unchecked_byte_length: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> { *(*this).unchecked_byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_10 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::uint_ptr_constant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_13 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub a: *mut JSGraphAssembler,
    pub view: *mut TNode<JSArrayBufferView>,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_13 {
    #[inline]
    pub unsafe fn call(this: *const Self, byte_size: TNode<UintPtrT>) -> TNode<UintPtrT> {
        let mut shift_opt = ArrayBufferViewAccessBuilder::try_compute_static_element_shift((*this).this_);
        if shift_opt.to_bool() {
            let all_bits: usize = usize::MAX;
            if *optional::<i32>::deref_mut(&raw mut shift_opt) == 0 {
                return byte_size;
            }
            return TNode::unchecked_cast(GraphAssembler::word_and(
                (*this).a as *mut GraphAssembler,
                byte_size.to_node_ptr(),
                GraphAssembler::uint_ptr_constant(
                    (*this).a as *mut GraphAssembler,
                    all_bits.wrapping_shl(*optional::<i32>::deref_mut(&raw mut shift_opt) as u32),
                )
                .to_node_ptr(),
            ));
        }
        let typed_array_map = JSGraphAssembler::load_field::<Map>(
            (*this).a,
            &AccessBuilder::for_map(
                WriteBarrierKind::NoWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
        );
        let elements_kind = JSGraphAssembler::load_elements_kind((*this).a, typed_array_map);
        let element_shift = JSGraphAssembler::lookup_byte_shift_for_elements_kind((*this).a, elements_kind);
        TNode::unchecked_cast(GraphAssembler::word_shl(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::word_shr(
                (*this).a as *mut GraphAssembler,
                byte_size.to_node_ptr(),
                element_shift.to_node_ptr(),
            ),
            element_shift.to_node_ptr(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_2 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub buffer: *mut TNode<HeapObject>,
    pub view: *mut TNode<JSArrayBufferView>,
    pub a: *mut JSGraphAssembler,
    pub round_down_to_element_size: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_13,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::expect_true(JSGraphAssemblerIfBuilder1::<
                    UintPtrT,
                    Word32T,
                >::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_4 {
                                round_down_to_element_size: (*this).round_down_to_element_size,
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_11>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_11 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_4 {
    pub round_down_to_element_size: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_13,
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_13::call(
            (*this).round_down_to_element_size,
            GraphAssembler::uint_ptr_sub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_11 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::uint_ptr_constant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_3 {
    pub a: *mut JSGraphAssembler,
    pub buffer: *mut TNode<HeapObject>,
    pub context: *mut TNode<Context>,
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub round_down_to_element_size: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_13,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let temp = TNodeNumber::unchecked_cast(
            GraphAssembler::type_guard::<Object>(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::get()).js_array_buffer_view_byte_length_type,
                JSGraphAssembler::js_call_runtime1(
                    (*this).a,
                    FunctionId::GrowableSharedArrayBufferByteLength,
                    TNode::<Object>::from_t_node_heap_object(*(*this).buffer),
                    *(*this).context,
                    optional::<FrameState>::from_nullopt_t(NULLOPT),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite),
                ),
            )
            .to_node_ptr(),
        );
        let mut byte_length =
            JSGraphAssembler::enter_machine_graph::<Union<Smi, HeapNumber>, UintPtrT>((*this).a, temp, UseInfo::word());
        let mut byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, function_2<TNode<UintPtrT>>);
            rt::temp!(t_3, function_2<TNode<UintPtrT>>);
            JSGraphAssembler::machine_select_if::<UintPtrT>(
                t.p(),
                (*this).a,
                GraphAssembler::word32_and(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::uint_ptr_constant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::MAX_BYTE_LENGTH,
                        ),
                    )),
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than_or_equal(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::expect_true(JSGraphAssemblerIfBuilder1::<
                    UintPtrT,
                    Word32T,
                >::else_(
                    JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_5 {
                                round_down_to_element_size: (*this).round_down_to_element_size,
                                a: (*this).a,
                                byte_length: &raw mut byte_length,
                                byte_offset: &raw mut byte_offset,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_12>(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildByteLengthClosure_12 { a: (*this).a },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_5 {
    pub round_down_to_element_size: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_13,
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_13::call(
            (*this).round_down_to_element_size,
            GraphAssembler::uint_ptr_sub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_12 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::uint_ptr_constant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_6 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub rab_tracking: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2,
    pub gsab_tracking: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<TNode<UintPtrT>>);
        rt::temp!(t_3, function_2<TNode<UintPtrT>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>(
                        t_2.p(),
                        *(*this).rab_tracking,
                    );
                    t_2.live()
                }),
                {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>(
                        t_3.p(),
                        *(*this).gsab_tracking,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildByteLengthClosure_7 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub rab_fixed: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure,
    pub gsab_fixed_or_normal: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8,
}

impl ArrayBufferViewAccessBuilderBuildByteLengthClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, function_2<TNode<UintPtrT>>);
        rt::temp!(t_3, function_2<TNode<UintPtrT>>);
        JSGraphAssembler::machine_select_if::<UintPtrT>(t.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 }>(
            JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::else_(
                JSGraphAssemblerIfBuilder1::<UintPtrT, Word32T>::then(t.live(), {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure>(
                        t_2.p(),
                        *(*this).rab_fixed,
                    );
                    t_2.live()
                }),
                {
                    function_2::<TNode<UintPtrT>>::construct::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_8>(
                        t_3.p(),
                        *(*this).gsab_fixed_or_normal,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn build_detached_or_out_of_bounds_check(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
    ) -> TNode<Word32T> {
        let a = (*this).assembler;
        // Load the underlying buffer and its bitfield.
        let mut buffer = JSGraphAssembler::load_field::<HeapObject>(
            a,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
        );
        // Mask the detached bit.
        let mut detached_bit = JSGraphAssembler::array_buffer_detached_bit(a, buffer);
        // If we statically know we cannot have rab/gsab backed, we are done here.
        if !Self::maybe_rab_gsab(this) {
            return detached_bit;
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::enter_machine_graph::<Word32T, Word32T>(
            a,
            JSGraphAssembler::load_field::<Word32T>(
                a,
                &AccessBuilder::for_js_array_buffer_view_bit_field(),
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(view),
            ),
            UseInfo::truncating_word32(),
        );
        let mut length_tracking_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsLengthTracking as u32,
            )),
        );
        let backed_by_rab_bit = GraphAssembler::word32_and(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                a as *mut GraphAssembler,
                JSArrayBufferViewFlag::IsBackedByRab as u32,
            )),
        );
        let mut rab_length_tracking = ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            detached_bit: &raw mut detached_bit,
        };
        let mut rab_fixed = ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            detached_bit: &raw mut detached_bit,
        };
        // Dispatch depending on rab/gsab and length tracking.
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<Word32T, Word32T>);
            rt::temp!(t_2, function_2<TNode<Word32T>>);
            rt::temp!(t_3, function_2<TNode<Word32T>>);
            JSGraphAssembler::machine_select_if::<Word32T>(t.p(), a, backed_by_rab_bit);
            JSGraphAssemblerIfBuilder1::<Word32T, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                JSGraphAssemblerIfBuilder1::<Word32T, Word32T>::else_(
                    JSGraphAssemblerIfBuilder1::<Word32T, Word32T>::then(t.live(), {
                        function_2::<TNode<Word32T>>::construct::<
                            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
                        >(
                            t_2.p(),
                            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3 {
                                a,
                                length_tracking_bit: &raw mut length_tracking_bit,
                                rab_length_tracking: &raw mut rab_length_tracking,
                                rab_fixed: &raw mut rab_fixed,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<Word32T>>::construct::<
                            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
                        >(
                            t_3.p(),
                            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4 {
                                detached_bit: &raw mut detached_bit,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
    pub detached_bit: *mut TNode<Word32T>,
}

impl ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        let byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        GraphAssembler::word32_or(
            (*this).a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(*(*this).detached_bit),
            SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than(
                (*this).a as *mut GraphAssembler,
                underlying_byte_length,
                byte_offset,
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
    pub detached_bit: *mut TNode<Word32T>,
}

impl ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        let unchecked_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_length(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_view_byte_offset(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(*(*this).view),
            &UseInfo::word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::machine_load_field(
            (*this).this_,
            &AccessBuilder::for_js_array_buffer_byte_length(),
            *(*this).buffer,
            &UseInfo::word(),
        );
        GraphAssembler::word32_or(
            (*this).a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(*(*this).detached_bit),
            SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(GraphAssembler::uint_ptr_less_than(
                (*this).a as *mut GraphAssembler,
                underlying_byte_length,
                GraphAssembler::uint_ptr_add((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3 {
    pub a: *mut JSGraphAssembler,
    pub length_tracking_bit: *mut TNode<Word32T>,
    pub rab_length_tracking: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
    pub rab_fixed: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
}

impl ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<Word32T, Word32T>);
        rt::temp!(t_2, function_2<TNode<Word32T>>);
        rt::temp!(t_3, function_2<TNode<Word32T>>);
        JSGraphAssembler::machine_select_if::<Word32T>(t.p(), (*this).a, *(*this).length_tracking_bit);
        JSGraphAssemblerIfBuilder1::<Word32T, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
            JSGraphAssemblerIfBuilder1::<Word32T, Word32T>::else_(
                JSGraphAssemblerIfBuilder1::<Word32T, Word32T>::then(t.live(), {
                    function_2::<TNode<Word32T>>::construct::<
                        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
                    >(t_2.p(), *(*this).rab_length_tracking);
                    t_2.live()
                }),
                {
                    function_2::<TNode<Word32T>>::construct::<
                        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
                    >(t_3.p(), *(*this).rab_fixed);
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4 {
    pub detached_bit: *mut TNode<Word32T>,
}

impl ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> { *(*this).detached_bit }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn machine_load_field(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode<HeapObject>,
        use_info: *const UseInfo,
    ) -> TNode<UintPtrT> {
        JSGraphAssembler::enter_machine_graph::<UintPtrT, UintPtrT>(
            (*this).assembler,
            JSGraphAssembler::load_field::<UintPtrT>((*this).assembler, access, object),
            *use_info,
        )
    }
}

impl rt::Destroy for ArrayBufferViewAccessBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBufferViewAccessBuilder) { ArrayBufferViewAccessBuilder::destroy(this) }
}

impl Call<ElementsKind, bool, ElementsKind, 0, 0, 0> for MaybeRabGsabClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, e: ElementsKind) -> bool { MaybeRabGsabClosure::call(this, e) }
}

impl Call<ElementsKind, bool, ElementsKind, 0, 0, 0> for TryComputeStaticElementShiftClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, e: ElementsKind) -> bool { TryComputeStaticElementShiftClosure::call(this, e) }
}

impl Call<ElementsKind, bool, ElementsKind, 0, 0, 0> for TryComputeStaticElementSizeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, e: ElementsKind) -> bool { TryComputeStaticElementSizeClosure::call(this, e) }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> { ArrayBufferViewAccessBuilderBuildLengthClosure::call(this) }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_9::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_10::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_5::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_11 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_11::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_4::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_6::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_12 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_12::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_7::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildLengthClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildLengthClosure_8::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_8::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_9::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_10::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_4::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_11 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_11::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_5::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_12 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_12::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_6::call(this)
    }
}

impl selftest_selection::Call<TNode<UintPtrT>, 0> for ArrayBufferViewAccessBuilderBuildByteLengthClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilderBuildByteLengthClosure_7::call(this)
    }
}

impl selftest_selection::Call<TNode<Word32T>, 0>
    for ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Word32T> {
        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Word32T>, 0>
    for ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Word32T> {
        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNode<Word32T>, 0>
    for ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Word32T> {
        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNode<Word32T>, 0>
    for ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Word32T> {
        ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4::call(this)
    }
}

impl JSGraphAssembler {
    /// Computes the byte length for a given {array_buffer_view}. If the set of
    /// possible ElementsKinds is known statically pass as
    /// {elements_kinds_candidates} to allow the assembler to generate more
    /// efficient code. Pass an empty {elements_kinds_candidates} to generate code
    /// that is generic enough to handle all ElementsKinds.
    pub unsafe fn array_buffer_view_byte_length(
        this: *mut Self,
        array_buffer_view: TNode<JSArrayBufferView>,
        instance_type: InstanceType,
        elements_kinds_candidates: *mut SetElementsKind,
        context: TNode<Context>,
    ) -> TNodeNumber {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t, SetElementsKind);
            SetElementsKind::construct_move(t.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::construct(builder, this, instance_type, t.live());
        }
        let _builder = rt::guard(builder);
        Self::exit_machine_graph::<UintPtrT, Union<Smi, HeapNumber>>(
            this,
            ArrayBufferViewAccessBuilder::build_byte_length(builder, array_buffer_view, context),
            MachineType::PointerRepresentation(),
            (*TypeCache::get()).js_array_buffer_byte_length_type,
        )
    }

    /// Load just the detached bit on a TypedArray or DataView. For the full
    /// detached and out-of-bounds check on TypedArrays, please use
    /// check_if_typed_array_was_detached_or_out_of_bounds.
    pub unsafe fn array_buffer_detached_bit(this: *mut Self, buffer: TNode<HeapObject>) -> TNode<Word32T> {
        let bitfield = Self::enter_machine_graph::<Word32T, Word32T>(
            this,
            Self::load_field::<Word32T>(this, &AccessBuilder::for_js_array_buffer_bit_field(), buffer),
            UseInfo::truncating_word32(),
        );
        GraphAssembler::word32_and(
            this as *mut GraphAssembler,
            SloppyTNode::<Word32T>::from_t_node(bitfield),
            SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                this as *mut GraphAssembler,
                BitFieldBool2U32::MASK_BOOL,
            )),
        )
    }

    pub unsafe fn array_buffer_view_detached_bit(
        this: *mut Self,
        array_buffer_view: TNode<JSArrayBufferView>,
    ) -> TNode<Word32T> {
        let buffer = Self::load_field::<HeapObject>(
            this,
            &AccessBuilder::for_js_array_buffer_view_buffer(),
            TNode::<HeapObject>::from_t_node_js_array_buffer_view(array_buffer_view),
        );
        Self::array_buffer_detached_bit(this, buffer)
    }

    /// Computes the length for a given {typed_array}. If the set of possible
    /// ElementsKinds is known statically pass as {elements_kinds_candidates} to
    /// allow the assembler to generate more efficient code. Pass an empty
    /// {elements_kinds_candidates} to generate code that is generic enough to
    /// handle all ElementsKinds.
    pub unsafe fn typed_array_length(
        this: *mut Self,
        typed_array: TNode<JSTypedArray>,
        elements_kinds_candidates: *mut SetElementsKind,
        context: TNode<Context>,
    ) -> TNodeNumber {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t, SetElementsKind);
            SetElementsKind::construct_move(t.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::construct(builder, this, instance_types::JS_TYPED_ARRAY_TYPE, t.live());
        }
        let _builder = rt::guard(builder);
        Self::exit_machine_graph::<UintPtrT, Union<Smi, HeapNumber>>(
            this,
            ArrayBufferViewAccessBuilder::build_length(
                builder,
                TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array),
                context,
            ),
            MachineType::PointerRepresentation(),
            (*TypeCache::get()).js_typed_array_length_type,
        )
    }

    /// Performs the full detached check. This includes fixed-length RABs whos
    /// underlying buffer has been shrunk OOB.
    pub unsafe fn check_if_typed_array_was_detached_or_out_of_bounds(
        this: *mut Self,
        typed_array: TNode<JSTypedArray>,
        elements_kinds_candidates: *mut SetElementsKind,
        feedback: *const FeedbackSource,
    ) {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t, SetElementsKind);
            SetElementsKind::construct_move(t.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::construct(builder, this, instance_types::JS_TYPED_ARRAY_TYPE, t.live());
        }
        let _builder = rt::guard(builder);
        let detached_check = ArrayBufferViewAccessBuilder::build_detached_or_out_of_bounds_check(
            builder,
            TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array),
        );
        let is_not_detached = Self::exit_machine_graph::<BoolT, Boolean>(
            this,
            GraphAssembler::word32_equal(
                this as *mut GraphAssembler,
                SloppyTNode::<Word32T>::from_t_node(detached_check),
                SloppyTNode::<Word32T>::from_t_node_2::<Uint32T>(GraphAssembler::uint32_constant(
                    this as *mut GraphAssembler,
                    0,
                )),
            ),
            MachineRepresentation::Bit,
            Type::boolean(),
        );
        Self::check_if(this, is_not_detached.to_node_ptr(), DeoptimizeReason::ArrayBufferWasDetached, feedback);
    }

    pub unsafe fn lookup_byte_shift_for_elements_kind(
        this: *mut Self,
        elements_kind: TNode<Uint32T>,
    ) -> TNode<Uint32T> {
        let mut index = GraphAssembler::change_uint32_to_uint_ptr(
            this as *mut GraphAssembler,
            SloppyTNode::<Uint32T>::new(GraphAssembler::int32_sub(
                this as *mut GraphAssembler,
                elements_kind.to_node_ptr(),
                GraphAssembler::uint32_constant(
                    this as *mut GraphAssembler,
                    ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u32,
                )
                .to_node_ptr(),
            )),
        );
        // Make sure we don't read out of bounds in case the elements_kind value is
        // not trusted.
        let table_size: usize = 32;
        index = TNode::<UintPtrT>::unchecked_cast(GraphAssembler::word_and(
            this as *mut GraphAssembler,
            index.to_node_ptr(),
            GraphAssembler::uint_ptr_constant(this as *mut GraphAssembler, table_size - 1).to_node_ptr(),
        ));
        let shift_table = TNode::<RawPtrT>::unchecked_cast(GraphAssembler::external_constant(
            this as *mut GraphAssembler,
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_shifts(),
        ));
        TNode::from_t_node_uint8_t(TNode::<Uint8T>::unchecked_cast(GraphAssembler::load(
            this as *mut GraphAssembler,
            MachineType::Uint8(),
            shift_table.to_node_ptr(),
            index.to_node_ptr(),
        )))
    }

    pub unsafe fn lookup_byte_size_for_elements_kind(this: *mut Self, elements_kind: TNode<Uint32T>) -> TNode<Uint32T> {
        let mut index = GraphAssembler::change_uint32_to_uint_ptr(
            this as *mut GraphAssembler,
            SloppyTNode::<Uint32T>::new(GraphAssembler::int32_sub(
                this as *mut GraphAssembler,
                elements_kind.to_node_ptr(),
                GraphAssembler::uint32_constant(
                    this as *mut GraphAssembler,
                    ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u32,
                )
                .to_node_ptr(),
            )),
        );
        // Make sure we don't read out of bounds in case the elements_kind value is
        // not trusted.
        let table_size: usize = 32;
        index = TNode::<UintPtrT>::unchecked_cast(GraphAssembler::word_and(
            this as *mut GraphAssembler,
            index.to_node_ptr(),
            GraphAssembler::uint_ptr_constant(this as *mut GraphAssembler, table_size - 1).to_node_ptr(),
        ));
        let size_table = TNode::<RawPtrT>::unchecked_cast(GraphAssembler::external_constant(
            this as *mut GraphAssembler,
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_sizes(),
        ));
        TNode::from_t_node_uint8_t(TNode::<Uint8T>::unchecked_cast(GraphAssembler::load(
            this as *mut GraphAssembler,
            MachineType::Uint8(),
            size_table.to_node_ptr(),
            index.to_node_ptr(),
        )))
    }

    pub unsafe fn js_call_runtime1(
        this: *mut Self,
        mut function_id: FunctionId,
        mut arg0: TNode<Object>,
        mut context: TNode<Context>,
        mut frame_state: optional<FrameState>,
        mut properties: Flags<OperatorProperty, u8>,
    ) -> TNode<Object> {
        rt::temp!(t, function_2<TNode<Object>>);
        function_2::<TNode<Object>>::construct::<JSCallRuntime1Closure>(
            t.p(),
            JSCallRuntime1Closure {
                frame_state: &raw mut frame_state,
                this_: this,
                function_id: &raw mut function_id,
                properties: &raw mut properties,
                arg0: &raw mut arg0,
                context: &raw mut context,
            },
        );
        Self::may_throw(this, t.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallRuntime1Closure {
    pub frame_state: *mut optional<FrameState>,
    pub this_: *mut JSGraphAssembler,
    pub function_id: *mut FunctionId,
    pub properties: *mut Flags<OperatorProperty, u8>,
    pub arg0: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
}

impl JSCallRuntime1Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        if (*(*this).frame_state).base.base.base.base.base.has_value() {
            GraphAssembler::add_node::<Object>(
                (*this).this_ as *mut GraphAssembler,
                TFGraph::new_node_context(
                    GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                    JSOperatorBuilder::call_runtime_with_arity(
                        JSGraphAssembler::javascript((*this).this_),
                        *(*this).function_id,
                        1,
                        *(*this).properties,
                    ),
                    *(*this).arg0,
                    *(*this).context,
                    (*optional::<FrameState>::deref_mut((*this).frame_state)).base.base.to_node_ptr(),
                    GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                    GraphAssembler::control((*this).this_ as *const GraphAssembler),
                ),
            )
        } else {
            GraphAssembler::add_node::<Object>(
                (*this).this_ as *mut GraphAssembler,
                TFGraph::new_node_t_node_effect::<Object, Context>(
                    GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                    JSOperatorBuilder::call_runtime_with_arity(
                        JSGraphAssembler::javascript((*this).this_),
                        *(*this).function_id,
                        1,
                        *(*this).properties,
                    ),
                    *(*this).arg0,
                    *(*this).context,
                    GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                    GraphAssembler::control((*this).this_ as *const GraphAssembler),
                ),
            )
        }
    }
}

impl selftest_selection::Call<TNode<Object>, 0> for JSCallRuntime1Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSCallRuntime1Closure::call(this) }
}

impl JSGraphAssembler {
    pub unsafe fn js_call_runtime2(
        this: *mut Self,
        mut function_id: FunctionId,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut context: TNode<Context>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        rt::temp!(t, function_2<TNode<Object>>);
        function_2::<TNode<Object>>::construct::<JSCallRuntime2Closure>(
            t.p(),
            JSCallRuntime2Closure {
                this_: this,
                function_id: &raw mut function_id,
                arg0: &raw mut arg0,
                arg1: &raw mut arg1,
                context: &raw mut context,
                frame_state: &raw mut frame_state,
            },
        );
        Self::may_throw(this, t.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallRuntime2Closure {
    pub this_: *mut JSGraphAssembler,
    pub function_id: *mut FunctionId,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
    pub frame_state: *mut FrameState,
}

impl JSCallRuntime2Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_object_frame_state(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::call_runtime_with_arity(
                    JSGraphAssembler::javascript((*this).this_),
                    *(*this).function_id,
                    2,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                ),
                *(*this).arg0,
                *(*this).arg1,
                *(*this).context,
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl selftest_selection::Call<TNode<Object>, 0> for JSCallRuntime2Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSCallRuntime2Closure::call(this) }
}

impl GraphAssembler {
    pub unsafe fn type_guard_node(this: *mut Self, type_: Type, value: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), type_),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn checkpoint(this: *mut Self, frame_state: FrameState) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_frame_state(
                Self::graph(this),
                CommonOperatorBuilder::checkpoint(Self::common(this)),
                frame_state,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn debug_break(this: *mut Self) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_control_effect(
                Self::graph(this),
                MachineOperatorBuilder::debug_break(Self::machine(this)),
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn unreachable(this: *mut Self) -> *mut Node {
        let result = Self::unreachable_without_connect_to_end(this);
        Self::connect_unreachable_to_end(this);
        Self::initialize_effect_control(this, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        result
    }

    /// This special variant doesn't connect the Unreachable node to end, and does
    /// not reset current effect/control. Intended only for special use-cases like
    /// lowering DeadValue.
    pub unsafe fn unreachable_without_connect_to_end(this: *mut Self) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_control_effect(
                Self::graph(this),
                CommonOperatorBuilder::unreachable(Self::common(this)),
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn stack_slot(this: *mut Self, size: i32, alignment: i32, is_tagged: bool) -> TNode<RawPtrT> {
        Self::add_node::<RawPtrT>(
            this,
            TFGraph::new_node_2(
                Self::graph(this),
                MachineOperatorBuilder::stack_slot_i32(Self::machine(this), size, alignment, is_tagged),
            ),
        )
    }

    pub unsafe fn adapt_local_argument(this: *mut Self, argument: *mut Node) -> *mut Node {
        // With indirect locals, the argument has to be stored on the stack and the
        // slot address is passed.
        let stack_slot =
            Self::stack_slot(this, size_of::<usize>() as i32, align_of::<usize>() as i32, true).to_node_ptr();
        Self::store_i32(
            this,
            StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
            stack_slot,
            0,
            Self::bitcast_tagged_to_word(this, argument),
        );
        stack_slot
    }

    pub unsafe fn store(
        this: *mut Self,
        rep: StoreRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_node_effect_2(
                Self::graph(this),
                MachineOperatorBuilder::store(Self::machine(this), rep),
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn store_i32(
        this: *mut Self,
        rep: StoreRepresentation,
        object: *mut Node,
        offset: i32,
        value: *mut Node,
    ) -> *mut Node {
        Self::store(this, rep, object, Self::int_ptr_constant(this, offset as isize), value)
    }

    pub unsafe fn load(this: *mut Self, type_: MachineType, object: *mut Node, offset: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                MachineOperatorBuilder::load(Self::machine(this), type_),
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn load_i32(this: *mut Self, type_: MachineType, object: *mut Node, offset: i32) -> *mut Node {
        Self::load(this, type_, object, Self::int_ptr_constant(this, offset as isize))
    }

    pub unsafe fn store_unaligned(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        let op: *const Operator = if matches!(rep, MachineRepresentation::Word8)
            || MachineOperatorBuilder::unaligned_store_supported(Self::machine(this), rep)
        {
            MachineOperatorBuilder::store(
                Self::machine(this),
                StoreRepresentation::new(rep, WriteBarrierKind::NoWriteBarrier),
            )
        } else {
            MachineOperatorBuilder::unaligned_store(Self::machine(this), rep)
        };
        Self::add_node_2(
            this,
            TFGraph::new_node_node_node_effect_2(
                Self::graph(this),
                op,
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn load_unaligned(
        this: *mut Self,
        type_: MachineType,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        let op: *const Operator = if matches!(type_.representation(), MachineRepresentation::Word8)
            || MachineOperatorBuilder::unaligned_load_supported(Self::machine(this), type_.representation())
        {
            MachineOperatorBuilder::load(Self::machine(this), type_)
        } else {
            MachineOperatorBuilder::unaligned_load(Self::machine(this), type_)
        };
        Self::add_node_2(
            this,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                op,
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn trapping_store(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_node_effect_2(
                Self::graph(this),
                MachineOperatorBuilder::trapping_store(Self::machine(this), rep),
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn trapping_load(
        this: *mut Self,
        type_: MachineType,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                MachineOperatorBuilder::trapping_load(Self::machine(this), type_),
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn load_trap_on_null(
        this: *mut Self,
        type_: MachineType,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                MachineOperatorBuilder::load_trap_on_null(Self::machine(this), type_),
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn store_trap_on_null(
        this: *mut Self,
        rep: StoreRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_node_effect_2(
                Self::graph(this),
                MachineOperatorBuilder::store_trap_on_null(Self::machine(this), rep),
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn retain(this: *mut Self, buffer: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_node_operator(
                Self::graph(this),
                CommonOperatorBuilder::retain(Self::common(this)),
                buffer,
                Self::effect(this),
            ),
        )
    }

    pub unsafe fn int_ptr_add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                if MachineOperatorBuilder::is64(Self::machine(this)) {
                    MachineOperatorBuilder::int64_add(Self::machine(this))
                } else {
                    MachineOperatorBuilder::int32_add(Self::machine(this))
                },
                a,
                b,
            ),
        )
    }

    pub unsafe fn int_ptr_sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                if MachineOperatorBuilder::is64(Self::machine(this)) {
                    MachineOperatorBuilder::int64_sub(Self::machine(this))
                } else {
                    MachineOperatorBuilder::int32_sub(Self::machine(this))
                },
                a,
                b,
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn plain_primitive_to_number(this: *mut Self, value: TNode<Object>) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_object(
                GraphAssembler::graph(this as *const GraphAssembler),
                Self::plain_primitive_to_number_operator(this),
                Self::plain_primitive_to_number_builtin_constant(this),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
            ),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn bitcast_word_to_tagged_signed(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_word_to_tagged_signed(Self::machine(this)),
                value,
            ),
        )
    }

    pub unsafe fn bitcast_word_to_tagged(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_word_to_tagged(Self::machine(this)),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn bitcast_tagged_to_word(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_tagged_to_word(Self::machine(this)),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn bitcast_tagged_to_word_for_tag_and_smi_bits(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_tagged_to_word_for_tag_and_smi_bits(Self::machine(this)),
                value,
            ),
        )
    }

    pub unsafe fn bitcast_maybe_object_to_word(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                MachineOperatorBuilder::bitcast_maybe_object_to_word(Self::machine(this)),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn deoptimize_if(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
        condition: *mut Node,
        frame_state: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                CommonOperatorBuilder::deoptimize_if(Self::common(this), reason, feedback),
                condition,
                frame_state,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn deoptimize_if_not(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
        condition: *mut Node,
        frame_state: *mut Node,
    ) -> *mut Node {
        Self::add_node_2(
            this,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                CommonOperatorBuilder::deoptimize_unless(Self::common(this), reason, feedback),
                condition,
                frame_state,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn call_i32(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        inputs_size: i32,
        inputs: *mut *mut Node,
    ) -> TNode<Object> {
        Self::call_operator_i32(
            this,
            CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            inputs_size,
            inputs,
        )
    }

    pub unsafe fn call_operator_i32(
        this: *mut Self,
        op: *const Operator,
        inputs_size: i32,
        inputs: *mut *mut Node,
    ) -> TNode<Object> {
        Self::add_node::<Object>(
            this,
            TFGraph::new_node_with_input_count(Self::graph(this), op, inputs_size, inputs, false),
        )
    }

    pub unsafe fn tail_call(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        inputs_size: i32,
        inputs: *mut *mut Node,
    ) {
        let node = Self::add_node_2(
            this,
            TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::tail_call(Self::common(this), call_descriptor),
                inputs_size,
                inputs,
                false,
            ),
        );
        // Unlike connect_unreachable_to_end, the tail_call node terminates a block; to
        // keep it live, it *must* be connected to End (also in Turboprop schedules).
        NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), node);
        // Setting effect, control to nullptr effectively terminates the current block
        // by disallowing the addition of new nodes until a new label has been bound.
        Self::initialize_effect_control(this, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
    }

    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn branch_with_critical_safety_check(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
    ) {
        let mut hint = BranchHint::None;
        if GraphAssemblerLabel0::is_deferred(if_true) != GraphAssemblerLabel0::is_deferred(if_false) {
            hint = if GraphAssemblerLabel0::is_deferred(if_false) { BranchHint::True } else { BranchHint::False };
        }
        Self::branch_impl_branch_semantics(this, (*this).default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn runtime_abort(this: *mut Self, reason: AbortReason) {
        // We used to insert a runtime_abort operation here, but that code was broken.
        // As it's currently not much used (and about to be replaced by turboshaft),
        // we now just insert a debug_break here.
        Self::debug_break(this);
    }

    pub unsafe fn connect_unreachable_to_end(this: *mut Self) {
        let throw_node = TFGraph::new_node_control_effect(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            Self::effect(this),
            Self::control(this),
        );
        NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), throw_node);
        if OptionalStorageBaseFnFunction_21::has_value_2(
            &raw const (*this).node_changed_callback.base.base.base.base.base,
        ) {
            function::<*const __policy_storage, *mut Node>::call_3(
                OptionalFn_20::deref_mut(&raw mut (*this).node_changed_callback),
                TFGraph::end(Self::graph(this)),
            );
        }
        (*this).control = MachineGraph::dead(Self::mcgraph(this));
        (*this).effect = (*this).control;
    }

    #[inline(always)]
    pub unsafe fn add_cloned_node(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::update_effect_control_with(this, node);
        node
    }

    /// Adds {node} to the current position and updates assembler's current effect
    /// and control.
    pub unsafe fn add_node_2(this: *mut Self, node: *mut Node) -> *mut Node {
        if !ZoneVector::<*mut Reducer>::empty(&raw const (*this).inline_reducers) && !(*this).inline_reductions_blocked
        {
            // Reducers may add new nodes to the graph using this graph assembler,
            // however they should never introduce nodes that need further reduction,
            // so block reduction
            let _scope = rt::scoped(BlockInlineReduction::new(this));
            let mut reduction = Reduction::new(std::ptr::null_mut::<Node>());
            for reducer in rt::values(
                ZoneVector::<*mut Reducer>::begin(&raw mut (*this).inline_reducers),
                ZoneVector::<*mut Reducer>::end(&raw mut (*this).inline_reducers),
            ) {
                reduction = Reducer::reduce(reducer, node, std::ptr::null_mut::<ObserveNodeManager>());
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
                        Self::effect(this).base.to_node_ptr(),
                        Self::control(this).base.to_node_ptr(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::kill(node);
                    return replacement;
                }
            }
        }
        if matches!(Node::opcode(node), IrOpcodeValue::Terminate) {
            return node;
        }
        Self::update_effect_control_with(this, node);
        node
    }

    pub unsafe fn reset(this: *mut Self) {
        (*this).effect = std::ptr::null_mut::<Node>();
        (*this).control = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn initialize_effect_control(this: *mut Self, effect: *mut Node, control: *mut Node) {
        (*this).effect = effect;
        (*this).control = control;
    }
}

impl JSGraphAssembler {
    pub unsafe fn plain_primitive_to_number_operator(this: *mut Self) -> *const Operator {
        if !(*this).to_number_operator.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::PlainPrimitiveToNumber);
            let flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
                StubCallMode::CallCodeObject,
            );
            <SetOncePointer<Operator>>::set(
                &raw mut (*this).to_number_operator,
                CommonOperatorBuilder::call(GraphAssembler::common(this as *const GraphAssembler), call_descriptor),
            );
        }
        (*this).to_number_operator.get()
    }
}
