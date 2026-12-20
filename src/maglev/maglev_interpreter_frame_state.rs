// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-interpreter-frame-state.cc, src/maglev/maglev-interpreter-frame-state.h

use std::ptr;
use crate::imports::cout;
use crate::include::v8_internal::SMI_MAX_VALUE;
use crate::lib::algorithm::any_of_3;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{eq_unique_ptr, unique_ptr};
use crate::lib::optional::NULLOPT;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::{SetInlinedAllocation, SetPropertyKey, SetValueNodeTuple, SetValueNodeZoneAllocator};
use crate::lib::string::string;
use crate::lib::tuple::get_value_node;
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::{check_lt_2, unreachable};
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::threaded_list::{Next, ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::reglist_base::RegListBaseIterator;
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::compiler::bytecode_analysis::{BytecodeLoopAssignments, LoopInfo};
use crate::src::compiler::bytecode_liveness_map::{BytecodeLivenessState, BytecodeLivenessStateIterator};
use crate::src::compiler::heap_refs::print_object_ref;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel};
use crate::src::maglev::maglev_graph_printer::ProcessClosure;
use crate::src::maglev::maglev_ir::{
    CallKnownJSFunction, DeoptFrame, Float64ToTagged, HoleyFloat64ToTagged, InlinedAllocation, Input, Int32Constant,
    Int32ToNumber, IntPtrToNumber, Node, NodeBase, NumberConversionMode, Phi, PropertyKey, Uint32ToNumber,
    UnconditionalControlNode, UnsafeSmiTagInt32, UnsafeSmiTagUint32, ValueNode, ValueRepresentation, VirtualObjectList,
};
use crate::src::maglev::maglev_known_node_aspects::{AlternativeNodes, KnownNodeAspects, KnownNodeAspectsDeleter, NodeInfo};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, intersect_type, is_empty_node_type, node_type, node_type_is, node_type_is_smi,
    union_type,
};
use crate::src::maglev::maglev_regalloc::{ForEachDoubleRegister, ForEachGeneralRegister};
use crate::src::maglev::maglev_regalloc_data::{ALLOCATABLE_DOUBLE_REGISTER_COUNT, ALLOCATABLE_GENERAL_REGISTER_COUNT};
use crate::src::maglev::maglev_register_frame_array::RegisterFrameArray;
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger, TraceVirtualObjects, Tracer};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::zone::zone::{Construct, Zone};
use crate::src::zone::zone_containers::{ZoneSet, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterFrameState {
    pub frame: RegisterFrameArray<*mut ValueNode>,
    pub known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
}

impl InterpreterFrameState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { unique_ptr::destroy::<(), (), ()>(&raw mut (*this).known_node_aspects); }

    #[inline]
    pub unsafe fn new(
        info: *const MaglevCompilationUnit,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) -> Self {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        let mut this = Self {
            frame: RegisterFrameArray::<*mut ValueNode>::new(info),
            known_node_aspects: unique_ptr::new_move(&raw mut known_node_aspects),
        };
        *RegisterFrameArray::index_mut(&raw mut this.frame, Register::virtual_accumulator()) = ptr::null_mut();
        this
    }

    #[inline]
    pub unsafe fn set_accumulator(this: *mut Self, value: *mut ValueNode) {
        // Conversions should be stored in known_node_aspects/NodeInfo.
        *RegisterFrameArray::index_mut(&raw mut (*this).frame, Register::virtual_accumulator()) =
            ValueNode::unwrap(value);
    }

    #[inline]
    // DCHECK_NOT_NULL(frame[interpreter::Register::virtual_accumulator()]);
    // DCHECK(!frame[interpreter::Register::virtual_accumulator()]->is_conversion());
    pub unsafe fn accumulator(self) -> *mut ValueNode { *self.frame.index(Register::virtual_accumulator()) }

    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register, value: *mut ValueNode) {
        rt::dcheck!(
            !reg.is_parameter()
                || (reg.eq(Register::current_context())
                    || reg.eq(Register::function_closure())
                    || reg.eq(Register::virtual_accumulator())
                    || reg.to_parameter_index() >= 0)
        );
        // Conversions should be stored in known_node_aspects/NodeInfo.
        *RegisterFrameArray::index_mut(&raw mut (*this).frame, reg) = ValueNode::unwrap(value);
    }

    #[inline]
    // DCHECK_IMPLIES(reg.is_parameter(), reg == interpreter::Register::current_context() || reg ==
    //     interpreter::Register::function_closure() || reg == interpreter::Register::virtual_accumulator() ||
    //     reg.to_parameter_index() >= 0);
    // DCHECK_NOT_NULL(frame[reg]);
    // DCHECK(!frame[reg]->is_conversion());
    pub unsafe fn get(self, reg: Register) -> *mut ValueNode { *self.frame.index(reg) }

    #[inline]
    pub unsafe fn known_node_aspects_mut(this: *mut Self) -> *mut KnownNodeAspects { (*this).known_node_aspects.get() }

    #[inline]
    pub unsafe fn known_node_aspects(self) -> *const KnownNodeAspects { self.known_node_aspects.get() }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        this: *mut Self,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        // DCHECK_NOT_NULL(known_node_aspects);
        unique_ptr::assign_move::<(), (), ()>(&raw mut (*this).known_node_aspects, &raw mut known_node_aspects);
    }

    #[inline]
    pub unsafe fn take_known_node_aspects(this: *mut Self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        unique_ptr::new_move(&raw mut (*this).known_node_aspects)
    }

    #[inline]
    // DCHECK_NOT_NULL(known_node_aspects);
    pub unsafe fn virtual_objects(self) -> *const VirtualObjectList {
        KnownNodeAspects::virtual_objects_mut(self.known_node_aspects.arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactInterpreterFrameState {
    pub live_registers_and_accumulator: *mut *mut ValueNode,
    pub liveness: *const BytecodeLivenessState,
}

impl CompactInterpreterFrameState {
    #[inline]
    pub unsafe fn new(info: *const MaglevCompilationUnit, liveness: *const BytecodeLivenessState) -> Self {
        Self {
            live_registers_and_accumulator: Zone::allocate_array::<*mut ValueNode>(
                MaglevCompilationUnit::zone(info),
                Self::size_for(info, liveness),
            ),
            liveness,
        }
    }

    #[inline]
    pub unsafe fn with_state(
        info: *const MaglevCompilationUnit,
        liveness: *const BytecodeLivenessState,
        state: *const InterpreterFrameState,
    ) -> Self {
        let mut this = Self::new(info, liveness);
        Self::for_each_value_mut(&raw mut this, info, move |entry: *mut *mut ValueNode, reg: Register| {
            *entry = (*state).get(reg);
        });
        this
    }

    #[inline]
    pub unsafe fn for_each_parameter(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::from_parameter_index(i);
            f(*(*this).live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_parameter_closure(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::from_parameter_index(i);
            f((*this).live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_parameter_mut(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::from_parameter_index(i);
            f((*this).live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_parameter_mut_closure(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < MaglevCompilationUnit::parameter_count(info) as i32 {
            let reg = Register::from_parameter_index(i);
            f(*(*this).live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_local(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin = BytecodeLivenessState::begin((*this).liveness);
        let end = BytecodeLivenessState::end((*this).liveness);
        while BytecodeLivenessStateIterator::ne(&raw const begin, &raw const end) {
            let register_index = BytecodeLivenessStateIterator::deref(&raw const begin);
            let reg = Register::new(register_index);
            f(
                *(*this).live_registers_and_accumulator.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32 + Self::CONTEXT_REGISTER_COUNT)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessStateIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_local_closure(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin = BytecodeLivenessState::begin((*this).liveness);
        let end = BytecodeLivenessState::end((*this).liveness);
        while BytecodeLivenessStateIterator::ne(&raw const begin, &raw const end) {
            let register_index = BytecodeLivenessStateIterator::deref(&raw const begin);
            let reg = Register::new(register_index);
            f(
                (*this).live_registers_and_accumulator.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32 + Self::CONTEXT_REGISTER_COUNT)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessStateIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_local_mut(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin = BytecodeLivenessState::begin((*this).liveness);
        let end = BytecodeLivenessState::end((*this).liveness);
        while BytecodeLivenessStateIterator::ne(&raw const begin, &raw const end) {
            let register_index = BytecodeLivenessStateIterator::deref(&raw const begin);
            let reg = Register::new(register_index);
            f(
                (*this).live_registers_and_accumulator.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32 + Self::CONTEXT_REGISTER_COUNT)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessStateIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_local_mut_closure(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let mut begin = BytecodeLivenessState::begin((*this).liveness);
        let end = BytecodeLivenessState::end((*this).liveness);
        while BytecodeLivenessStateIterator::ne(&raw const begin, &raw const end) {
            let register_index = BytecodeLivenessStateIterator::deref(&raw const begin);
            let reg = Register::new(register_index);
            f(
                *(*this).live_registers_and_accumulator.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32 + Self::CONTEXT_REGISTER_COUNT)
                        .wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessStateIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_register(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_parameter_mut(this, info, f);
        f(Self::context_mut(this, info), Register::current_context());
        Self::for_each_local_mut(this, info, f);
    }

    #[inline]
    pub unsafe fn for_each_register_closure(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_parameter_mut_closure(this, info, f);
        f(*Self::context_mut(this, info), Register::current_context());
        Self::for_each_local_mut_closure(this, info, f);
    }

    #[inline]
    pub unsafe fn for_each_register_closure_2(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_parameter(this, info, f);
        f(*Self::context(this, info), Register::current_context());
        Self::for_each_local(this, info, f);
    }

    #[inline]
    pub unsafe fn for_each_register_closure_3(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_parameter_closure(this, info, f);
        f(Self::context(this, info), Register::current_context());
        Self::for_each_local_closure(this, info, f);
    }

    #[inline]
    pub unsafe fn for_each_value_mut(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_register(this, info, f);
        if BytecodeLivenessState::accumulator_is_live((*this).liveness) {
            f(Self::accumulator_mut(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn for_each_value_mut_2(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_register_closure(this, info, f);
        if BytecodeLivenessState::accumulator_is_live((*this).liveness) {
            f(*Self::accumulator_mut(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn for_each_value_3(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_register_closure_2(this, info, f);
        if BytecodeLivenessState::accumulator_is_live((*this).liveness) {
            let p = Self::accumulator(this, info);
            let a = Register::virtual_accumulator();
            f(*p, a);
        }
    }

    #[inline]
    pub unsafe fn for_each_value_2(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut *mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_register_closure_3(this, info, f);
        if BytecodeLivenessState::accumulator_is_live((*this).liveness) {
            f(Self::accumulator(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn for_each_value(
        this: *const Self,
        info: *const MaglevCompilationUnit,
        f: impl Fn(*mut ValueNode, Register) + Copy,
    ) {
        Self::for_each_register_closure_2(this, info, f);
        if BytecodeLivenessState::accumulator_is_live((*this).liveness) {
            f(*Self::accumulator(this, info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn liveness(this: *const Self) -> *const BytecodeLivenessState { (*this).liveness }

    #[inline]
    // DCHECK(liveness->accumulator_is_live());
    pub unsafe fn accumulator_mut(this: *mut Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator.add(Self::size(this, info).wrapping_sub(1))
    }

    #[inline]
    // DCHECK(liveness->accumulator_is_live());
    pub unsafe fn accumulator(this: *const Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator.add(Self::size(this, info).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn context_mut(this: *mut Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator.offset(MaglevCompilationUnit::parameter_count(info) as isize)
    }

    #[inline]
    pub unsafe fn context(this: *const Self, info: *const MaglevCompilationUnit) -> *mut *mut ValueNode {
        (*this).live_registers_and_accumulator.offset(MaglevCompilationUnit::parameter_count(info) as isize)
    }

    #[inline]
    pub unsafe fn get_value_of(this: *const Self, reg: Register, info: *const MaglevCompilationUnit) -> *mut ValueNode {
        rt::dcheck!(reg.is_valid());
        if reg.eq(Register::current_context()) {
            return *Self::context(this, info);
        }
        if reg.eq(Register::virtual_accumulator()) {
            return *Self::accumulator(this, info);
        }
        if reg.is_parameter() {
            rt::dcheck!(reg.to_parameter_index() < MaglevCompilationUnit::parameter_count(info) as i32);
            return *(*this).live_registers_and_accumulator.offset(reg.to_parameter_index() as isize);
        }
        let mut live_reg: i32 = 0;
        // TODO(victorgomes): See if we can do better than a linear search here.
        let mut begin = BytecodeLivenessState::begin((*this).liveness);
        let end = BytecodeLivenessState::end((*this).liveness);
        while BytecodeLivenessStateIterator::ne(&raw const begin, &raw const end) {
            let register_index = BytecodeLivenessStateIterator::deref(&raw const begin);
            if reg.eq(Register::new(register_index)) {
                return *(*this).live_registers_and_accumulator.offset(
                    (MaglevCompilationUnit::parameter_count(info) as i32 + Self::CONTEXT_REGISTER_COUNT)
                        .wrapping_add(live_reg) as isize,
                );
            }
            live_reg = live_reg.wrapping_add(1);
            BytecodeLivenessStateIterator::inc(&raw mut begin);
        }
        // No value in this frame state.
        ptr::null_mut()
    }

    #[inline]
    pub unsafe fn size(this: *const Self, info: *const MaglevCompilationUnit) -> usize {
        Self::size_for(info, (*this).liveness)
    }

    #[inline]
    pub unsafe fn size_for(info: *const MaglevCompilationUnit, liveness: *const BytecodeLivenessState) -> usize {
        (MaglevCompilationUnit::parameter_count(info) as i32 + Self::CONTEXT_REGISTER_COUNT)
            .wrapping_add(BytecodeLivenessState::live_value_count(liveness)) as usize
    }

    /// TODO(leszeks): Only include the context register if there are any
    /// Push/PopContext calls.
    pub const CONTEXT_REGISTER_COUNT: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointRegisterState {
    pub values: [RegisterState; ALLOCATABLE_GENERAL_REGISTER_COUNT as usize],
    pub double_values: [RegisterState; ALLOCATABLE_DOUBLE_REGISTER_COUNT as usize],
}

impl MergePointRegisterState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).values = [
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
        ];
        (*this).double_values = [
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
            RegisterState::new(),
        ];
    }
}

rt::forward!(MergePointRegisterState as Construct: construct(this: *mut Self) = Self::construct);

impl MergePointRegisterState {
    #[inline]
    pub unsafe fn for_each_general_register_closure(
        this: *mut Self,
        f: impl Fn(register_x64::Register, RegisterState) + Copy,
    ) {
        let mut current_value = &raw mut (*this).values[0];
        let range = MaglevAssembler::get_allocatable_registers();
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            f(reg, *current_value);
            current_value = current_value.add(1);
            RegListBaseIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_general_register(
        this: *mut Self,
        f: impl Fn(register_x64::Register, *mut RegisterState) + Copy,
    ) {
        let mut current_value = &raw mut (*this).values[0];
        let range = MaglevAssembler::get_allocatable_registers();
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            f(reg, current_value);
            current_value = current_value.add(1);
            RegListBaseIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_double_register_closure(this: *mut Self, f: impl Fn(XMMRegister, RegisterState) + Copy) {
        let mut current_value = &raw mut (*this).double_values[0];
        let range = MaglevAssembler::get_allocatable_double_registers();
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            f(reg, *current_value);
            current_value = current_value.add(1);
            RegListBaseIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_double_register(this: *mut Self, f: impl Fn(XMMRegister, *mut RegisterState) + Copy) {
        let mut current_value = &raw mut (*this).double_values[0];
        let range = MaglevAssembler::get_allocatable_double_registers();
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            f(reg, current_value);
            current_value = current_value.add(1);
            RegListBaseIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_general_register_process_closure(this: *mut Self, f: *mut ProcessClosure) {
        let mut current_value = &raw mut (*this).values[0];
        let range = MaglevAssembler::get_allocatable_registers();
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            ProcessClosure::call(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBaseIterator::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn for_each_double_register_process_closure(this: *mut Self, f: *mut ProcessClosure) {
        let mut current_value = &raw mut (*this).double_values[0];
        let range = MaglevAssembler::get_allocatable_double_registers();
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::deref(&raw mut begin);
            ProcessClosure::call(f, reg, *current_value);
            current_value = current_value.add(1);
            RegListBaseIterator::inc(&raw mut begin);
        }
    }
}

impl ForEachGeneralRegister<RegisterState> for MergePointRegisterState {
    #[inline(always)]
    unsafe fn for_each_general_register(this: *mut Self, f: impl Fn(register_x64::Register, RegisterState) + Copy) {
        MergePointRegisterState::for_each_general_register_closure(this, f)
    }
}

impl ForEachGeneralRegister<*mut RegisterState> for MergePointRegisterState {
    #[inline(always)]
    unsafe fn for_each_general_register(
        this: *mut Self,
        f: impl Fn(register_x64::Register, *mut RegisterState) + Copy,
    ) {
        MergePointRegisterState::for_each_general_register(this, f)
    }
}

impl ForEachDoubleRegister<RegisterState> for MergePointRegisterState {
    #[inline(always)]
    unsafe fn for_each_double_register(this: *mut Self, f: impl Fn(XMMRegister, RegisterState) + Copy) {
        MergePointRegisterState::for_each_double_register_closure(this, f)
    }
}

impl ForEachDoubleRegister<*mut RegisterState> for MergePointRegisterState {
    #[inline(always)]
    unsafe fn for_each_double_register(this: *mut Self, f: impl Fn(XMMRegister, *mut RegisterState) + Copy) {
        MergePointRegisterState::for_each_double_register(this, f)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState {
    pub unit: *const MaglevCompilationUnit,
    pub predecessor_count: u32,
    pub predecessors_so_far: u32,
    pub bitfield: u32,
    pub merge_offset: i32,
    pub predecessors: *mut *mut BasicBlock,
    pub phis: ThreadedListBase<Phi>,
    pub frame_state: CompactInterpreterFrameState,
    pub known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    pub context_scope_info: ContextScopeInfo,
    /// {pre_predecessor_alternatives} is used to keep track of the alternatives
    /// of Phi inputs. Once the block has been merged, it's not used anymore.
    pub per_predecessor_alternatives: *mut ThreadedListBase<MergePointInterpreterFrameStateAlternatives>,
    /// Set by the register allocator, which only publishes it here once it is
    /// fully initialized. Never set when the Maglev graph is only used as
    /// Turbolev's frontend.
    pub register_state: *mut MergePointRegisterState,
}

impl MergePointInterpreterFrameState {
    /// For catch blocks, store the interpreter register holding the context.
    /// This will be the same value for all incoming merges.
    #[inline(always)]
    pub unsafe fn catch_block_context_register_value(&self) -> *mut Register {
        &raw const self.per_predecessor_alternatives as *mut Register
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasicBlockType {
    Default,
    LoopHeader,
    ExceptionHandlerStart,
    UnusedExceptionHandlerStart,
}

/// For each non-Phi value in the frame state, store its alternative
/// representations to avoid re-converting on Phi creation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameStateAlternatives {
    /// For now, Phis are tagged, so only store the tagged alternative.
    pub node_type: NodeType,
    pub tagged_alternative: *mut ValueNode,
    pub next: *mut MergePointInterpreterFrameStateAlternatives,
}

impl MergePointInterpreterFrameStateAlternatives {
    #[inline]
    pub unsafe fn new(node_info: *const NodeInfo) -> Self {
        Self {
            node_type: if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::UNKNOWN },
            tagged_alternative: if !node_info.is_null() {
                AlternativeNodes::tagged(NodeInfo::alternative(node_info))
            } else {
                ptr::null_mut()
            },
            next: ptr::null_mut(),
        }
    }

    #[inline]
    pub unsafe fn node_type(this: *const Self) -> NodeType { (*this).node_type }

    #[inline]
    pub unsafe fn tagged_alternative(this: *const Self) -> *mut ValueNode { (*this).tagged_alternative }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }
}

impl BasicBlockType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Default as i32 || number > Self::UnusedExceptionHandlerStart as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl MergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn context_scope_info(this: *const Self) -> ContextScopeInfo { (*this).context_scope_info }

    #[inline]
    pub unsafe fn has_context_scope_info(this: *const Self) -> bool { (*this).context_scope_info.has_value() }

    /// Merges a dead framestate (e.g. one which has been early terminated with a
    /// deopt).
    #[inline]
    pub unsafe fn merge_dead(this: *mut Self, compilation_unit: *const MaglevCompilationUnit, num: u32) {
        rt::dcheck!((*this).predecessor_count >= num);
        rt::dcheck!((*this).predecessors_so_far < (*this).predecessor_count);
        Self::reduce_phi_predecessor_count(this, num);
        (*this).predecessor_count = (*this).predecessor_count.wrapping_sub(num);
        rt::dcheck!((*this).predecessors_so_far <= (*this).predecessor_count);
    }

    /// Merges a dead loop framestate (e.g. one where the block containing the
    /// JumpLoop has been early terminated with a deopt).
    #[inline]
    pub unsafe fn merge_dead_loop(this: *mut Self, compilation_unit: *const MaglevCompilationUnit) {
        // This should be the last predecessor we try to merge.
        rt::dcheck!((*this).predecessors_so_far == (*this).predecessor_count.wrapping_sub(1));
        rt::dcheck!(Self::is_unmerged_loop(this));
        Self::merge_dead(this, compilation_unit, 1);
        // This means that this is no longer a loop.
        Self::clear_is_loop(this);
    }

    /// Clears dead loop state, after all merges have already be done.
    #[inline]
    pub unsafe fn turn_loop_into_regular_block(this: *mut Self) {
        rt::dcheck!(Self::is_loop(this));
        (*this).predecessor_count = (*this).predecessor_count.wrapping_sub(1);
        (*this).predecessors_so_far = (*this).predecessors_so_far.wrapping_sub(1);
        Self::reduce_phi_predecessor_count(this, 1);
        Self::clear_is_loop(this);
    }

    /// Returns and clears the known node aspects on this state. Expects to only
    /// ever be called once, when starting a basic block with this state.
    #[inline]
    // DCHECK_NOT_NULL(known_node_aspects);
    pub unsafe fn take_known_node_aspects(this: *mut Self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        unique_ptr::new_move(&raw mut (*this).known_node_aspects)
    }

    #[inline]
    pub unsafe fn clone_known_node_aspects(this: *mut Self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        KnownNodeAspects::clone((*this).known_node_aspects.arrow())
    }

    #[inline]
    pub unsafe fn clear_known_node_aspects(this: *mut Self) {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::reset(
            &raw mut (*this).known_node_aspects,
            ptr::null_mut(),
        );
    }

    #[inline]
    pub unsafe fn merge_node_aspects(this: *mut Self, zone: *mut Zone, known_node_aspects: *const KnownNodeAspects) {
        if !(*this).known_node_aspects.to_bool() {
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::clone(known_node_aspects)).0,
            );
        } else {
            KnownNodeAspects::merge((*this).known_node_aspects.arrow(), known_node_aspects, zone);
        }
    }

    #[inline]
    pub unsafe fn merge_node_aspects_unique_ptr(
        this: *mut Self,
        zone: *mut Zone,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        // DCHECK_NOT_NULL(known_node_aspects);
        if !(*this).known_node_aspects.to_bool() {
            unique_ptr::assign_move::<(), (), ()>(&raw mut (*this).known_node_aspects, &raw mut known_node_aspects);
        } else {
            // DCHECK_NE(known_node_aspects.get(), known_node_aspects.get());
            KnownNodeAspects::merge((*this).known_node_aspects.arrow(), known_node_aspects.deref(), zone);
        }
    }

    #[inline]
    pub unsafe fn frame_state(this: *const Self) -> *const CompactInterpreterFrameState {
        &raw const (*this).frame_state
    }

    #[inline]
    pub unsafe fn has_register_state(this: *const Self) -> bool { !(*this).register_state.is_null() }

    #[inline]
    // DCHECK_NOT_NULL(register_state);
    pub unsafe fn register_state(this: *mut Self) -> *mut MergePointRegisterState { (*this).register_state }

    #[inline]
    pub unsafe fn set_register_state(this: *mut Self, register_state: *mut MergePointRegisterState) {
        rt::dcheck!((*this).register_state.is_null());
        rt::dcheck!(!register_state.is_null());
        (*this).register_state = register_state;
    }

    #[inline]
    pub unsafe fn has_phi(this: *const Self) -> bool { !ThreadedListBase::is_empty(&raw const (*this).phis) }

    #[inline]
    pub unsafe fn phis(this: *mut Self) -> *mut ThreadedListBase<Phi> { &raw mut (*this).phis }

    /// Takes ownership of the phis of {from}, reparenting them to this merge
    /// state so that Phi::merge_state() stays consistent with the block they now
    /// belong to. {from}'s phi list is left empty.
    #[inline]
    pub unsafe fn take_phis_from(this: *mut Self, from: *mut Self) {
        let range = Self::phis(from);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let phi = *ThreadedListBaseIterator::deref(&raw mut begin);
            (*phi).merge_state = this;
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        ThreadedListBase::append(&raw mut (*this).phis, Self::phis(from));
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> u32 { (*this).predecessor_count }

    #[inline]
    pub unsafe fn predecessors_so_far(this: *const Self) -> u32 { (*this).predecessors_so_far }

    #[inline]
    // DCHECK_LE(predecessors_so_far, predecessor_count);
    // DCHECK_LT(i, predecessors_so_far);
    pub unsafe fn predecessor_at(this: *const Self, i: i32) -> *mut BasicBlock {
        *(*this).predecessors.offset(i as isize)
    }

    #[inline]
    pub unsafe fn set_predecessor_at(this: *mut Self, i: i32, val: *mut BasicBlock) {
        rt::dcheck!((*this).predecessors_so_far <= (*this).predecessor_count);
        rt::dcheck!((i as i128) < (*this).predecessors_so_far as i128);
        *(*this).predecessors.offset(i as isize) = val;
    }

    #[inline]
    pub unsafe fn is_loop(this: *const Self) -> bool {
        matches!(Self::basic_block_type(this), BasicBlockType::LoopHeader)
    }

    #[inline]
    // DCHECK(is_exception_handler());
    pub unsafe fn exception_handler_was_used(this: *const Self) -> bool {
        matches!(Self::basic_block_type(this), BasicBlockType::ExceptionHandlerStart)
    }

    #[inline]
    pub unsafe fn is_exception_handler(this: *const Self) -> bool {
        matches!(Self::basic_block_type(this), BasicBlockType::ExceptionHandlerStart)
            || matches!(Self::basic_block_type(this), BasicBlockType::UnusedExceptionHandlerStart)
    }

    #[inline]
    pub unsafe fn is_unmerged_loop(this: *const Self) -> bool {
        // If this is a loop and not all predecessors are set, then the loop isn't
        // merged yet.
        rt::dcheck!(!Self::is_loop(this) || (*this).predecessor_count > 0);
        Self::is_loop(this) && (*this).predecessors_so_far < (*this).predecessor_count
    }

    #[inline]
    pub unsafe fn basic_block_type(this: *const Self) -> BasicBlockType {
        <BitField<BasicBlockType, 0, 2>>::decode((*this).bitfield)
    }

    #[inline]
    pub unsafe fn is_resumable_loop(this: *const Self) -> bool {
        let res = <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>((*this).bitfield);
        rt::dcheck!(!res || Self::is_loop(this));
        res
    }

    #[inline]
    pub unsafe fn is_loop_with_peeled_iteration(this: *const Self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>((*this).bitfield)
    }

    #[inline]
    pub unsafe fn set_is_loop_with_peeled_iteration(this: *mut Self) {
        rt::dcheck!(Self::is_loop(this));
        rt::dcheck!(!Self::is_resumable_loop(this));
        (*this).bitfield = <BitField<bool, 3, 1>>::update::<
            { <BitField<bool, 3, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_3 },
            0,
        >((*this).bitfield, true);
    }

    #[inline]
    pub unsafe fn merge_offset(this: *const Self) -> i32 { (*this).merge_offset }

    #[inline]
    pub unsafe fn unit(this: *const Self) -> *const MaglevCompilationUnit { (*this).unit }

    #[inline]
    // DCHECK(is_exception_handler());
    pub unsafe fn catch_block_context_register(this: *const Self) -> Register {
        *(*this).catch_block_context_register_value()
    }

    #[inline]
    pub unsafe fn new_exception_phi(this: *mut Self, zone: *mut Zone, mut reg: Register) -> *mut ValueNode {
        rt::dcheck!((*this).predecessor_count == 0);
        rt::dcheck!((*this).predecessors.is_null());
        let result = NodeBase::make_usize_with_2_args::<
            Phi,
            *mut Self,
            *mut Register,
            *mut *mut Self,
            _,
            0,
            { NodeBase::OPCODE_OF_PHI as u16 },
            NodeBase,
        >(zone, 0, &mut { this }, &raw mut reg);
        ThreadedListBase::add(&raw mut (*this).phis, result);
        result as *mut ValueNode
    }
}

rt::forward!(MergePointInterpreterFrameStateAlternatives as Next: next(this: *mut Self) -> *mut *mut MergePointInterpreterFrameStateAlternatives = Self::next);

/// Merge states of loop headers carry additional fields. They are only created
/// by new_for_loop; is_loop() implies that the state is a
/// LoopMergePointInterpreterFrameState.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopMergePointInterpreterFrameState {
    pub base: MergePointInterpreterFrameState,
    pub loop_effects: *const LoopEffects,
    /// The KNA from the backedge (end of the loop).
    pub backedge_known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    pub loop_header_effect_epoch: u32,
    /// The deopt frame for the backedge, in case we want to insert a deopting
    /// conversion during phi untagging. It is set when visiting the JumpLoop.
    pub backedge_deopt_frame: *mut DeoptFrame,
}

impl LoopMergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn set_loop_effects(this: *mut Self, loop_effects: *mut LoopEffects) {
        (*this).loop_effects = loop_effects;
    }

    #[inline]
    pub unsafe fn loop_effects(this: *const Self) -> *const LoopEffects { (*this).loop_effects }

    #[inline]
    pub unsafe fn initialize_loop_effect_epoch(this: *mut Self, aspects: *const KnownNodeAspects) {
        (*this).loop_header_effect_epoch = (*aspects).effect_epoch;
    }

    #[inline]
    pub unsafe fn loop_has_effects(this: *const Self) -> bool {
        (*this).loop_header_effect_epoch == KnownNodeAspects::EFFECT_EPOCH_OVERFLOW
            || (*this).loop_header_effect_epoch != (*Self::backedge_known_node_aspects(this)).effect_epoch
    }

    #[inline]
    pub unsafe fn backedge_deopt_frame(this: *const Self) -> *mut DeoptFrame { (*this).backedge_deopt_frame }

    #[inline]
    // DCHECK_NOT_NULL(backedge_known_node_aspects);
    pub unsafe fn backedge_known_node_aspects(this: *const Self) -> *mut KnownNodeAspects {
        (*this).backedge_known_node_aspects.get()
    }

    #[inline]
    pub unsafe fn clear_backedge_known_node_aspects(this: *mut Self) {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::reset(
            &raw mut (*this).backedge_known_node_aspects,
            ptr::null_mut(),
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut BasicBlock,
        liveness: *const BytecodeLivenessState,
    ) {
        MergePointInterpreterFrameState::construct(
            this as *mut MergePointInterpreterFrameState,
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            BasicBlockType::LoopHeader,
            liveness,
            ContextScopeInfo::from_nullopt_t(NULLOPT),
        );
        (*this).loop_effects = ptr::null();
        (*this).backedge_known_node_aspects = unique_ptr::from_mutrtcvoid(ptr::null_mut());
        (*this).loop_header_effect_epoch = KnownNodeAspects::EFFECT_EPOCH_OVERFLOW;
        (*this).backedge_deopt_frame = ptr::null_mut();
    }
}

impl MergePointInterpreterFrameState {
    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn as_loop_header(this: *mut Self) -> *mut LoopMergePointInterpreterFrameState {
        this as *mut LoopMergePointInterpreterFrameState
    }

    #[inline]
    pub unsafe fn clear_is_loop(this: *mut Self) {
        if Self::is_loop(this) {
            LoopMergePointInterpreterFrameState::clear_backedge_known_node_aspects(Self::as_loop_header(this));
            Self::clear_known_node_aspects(this);
        }
        (*this).bitfield = <BitField<BasicBlockType, 0, 2>>::update::<
            { <BitField<BasicBlockType, 0, 2>>::MASK_BASIC_BLOCK_TYPE },
            0,
            0,
        >((*this).bitfield, BasicBlockType::Default);
        (*this).bitfield = <BitField<bool, 2, 1>>::update::<
            { <BitField<bool, 2, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_2 },
            0,
        >((*this).bitfield, false);
    }
}

// These asserts only exist to avoid accidentally bloating the merge states;
// the sizes can be increased if more fields are actually needed.
const _: () = assert!(size_of::<MergePointInterpreterFrameState>() == 104);

const _: () = assert!(size_of::<LoopMergePointInterpreterFrameState>() == 136);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopEffects {
    pub context_slot_written: ZoneSet<TupleValueNode>,
    pub objects_written: ZoneSet<*mut ValueNode>,
    pub keys_cleared: ZoneSet<PropertyKey>,
    pub allocations: ZoneSet<*mut InlinedAllocation>,
    pub unstable_aspects_cleared: bool,
    pub elements_kind_transitioned: bool,
    pub may_have_aliasing_contexts: bool,
}

impl LoopEffects {
    #[inline]
    pub unsafe fn construct(this: *mut Self, loop_header: i32, zone: *mut Zone) {
        ZoneSet::construct(&raw mut (*this).context_slot_written, zone);
        ZoneSet::construct(&raw mut (*this).objects_written, zone);
        ZoneSet::construct(&raw mut (*this).keys_cleared, zone);
        ZoneSet::construct(&raw mut (*this).allocations, zone);
        (*this).unstable_aspects_cleared = false;
        (*this).elements_kind_transitioned = false;
        (*this).may_have_aliasing_contexts = false;
    }

    #[inline]
    pub unsafe fn writes_context_slot_offset(this: *const Self, offset: i32) -> bool {
        any_of_3(
            SetValueNodeTuple::begin(&raw const (*this).context_slot_written.base),
            SetValueNodeTuple::end(&raw const (*this).context_slot_written.base),
            WritesContextSlotOffsetClosure { offset },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritesContextSlotOffsetClosure {
    pub offset: i32,
}

impl WritesContextSlotOffsetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const TupleValueNode) -> bool {
        *get_value_node::<i32, _>(key) == (*this).offset
    }
}

impl LoopEffects {
    #[inline]
    pub unsafe fn merge(this: *mut Self, other: *const Self) {
        if !(*this).unstable_aspects_cleared {
            (*this).unstable_aspects_cleared = (*other).unstable_aspects_cleared;
        }
        if !(*this).elements_kind_transitioned {
            (*this).elements_kind_transitioned = (*other).elements_kind_transitioned;
        }
        if !(*this).may_have_aliasing_contexts {
            (*this).may_have_aliasing_contexts = (*other).may_have_aliasing_contexts;
        }
        SetValueNodeTuple::insert_copy_with_last_tree_const_iterator::<()>(
            &raw mut (*this).context_slot_written.base,
            SetValueNodeTuple::begin(&raw const (*other).context_slot_written.base),
            SetValueNodeTuple::end(&raw const (*other).context_slot_written.base),
        );
        SetValueNodeZoneAllocator::insert_copy_with_last(
            &raw mut (*this).objects_written.base,
            SetValueNodeZoneAllocator::begin(&raw const (*other).objects_written.base),
            SetValueNodeZoneAllocator::end(&raw const (*other).objects_written.base),
        );
        SetPropertyKey::insert_copy_with_last(
            &raw mut (*this).keys_cleared.base,
            SetPropertyKey::begin(&raw const (*other).keys_cleared.base),
            SetPropertyKey::end(&raw const (*other).keys_cleared.base),
        );
        SetInlinedAllocation::insert_copy_with_last(
            &raw mut (*this).allocations.base,
            SetInlinedAllocation::begin(&raw const (*other).allocations.base),
            SetInlinedAllocation::end(&raw const (*other).allocations.base),
        );
    }
}

rt::forward!(WritesContextSlotOffsetClosure as CallWithArgsAndArgs<*const TupleValueNode, bool, TupleValueNode, (), 0, 0, 0>: call(this: *const Self, key: *const TupleValueNode) -> bool = Self::call);

impl InterpreterFrameState {
    pub unsafe fn copy_from(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        state: *mut MergePointInterpreterFrameState,
        preserve_known_node_aspects: bool,
    ) {
        let info = MaglevCompilationUnit::info(unit) as *const MaglevCompilationInfo;
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_ptr(
                    TraceLogger::shl_i8(
                        TraceLogger::shl_2(t_2.live(), TraceColor::INFO),
                        rt::literal(b"Copying frame state from merge @\0"),
                    ),
                    state,
                );
            }
        }
        if (*this).known_node_aspects.to_bool() {
            MergePointInterpreterFrameState::print_virtual_objects(state, info, *(*this).virtual_objects());
        }
        // Eagerly clear dead registers and the accumulator before populating live
        // values from the merge state. Skip dummy compilation units used by
        // SubgraphBase, where labels only merge modified variables and dominating
        // variables must remain intact in variable_frame.
        if !MaglevCompilationUnit::is_dummy(unit) {
            let mut reg: i32 = 0;
            while reg < MaglevCompilationUnit::register_count(unit) {
                *RegisterFrameArray::index_mut(&raw mut (*this).frame, Register::new(reg)) = ptr::null_mut();
                reg += 1;
            }
            *RegisterFrameArray::index_mut(&raw mut (*this).frame, Register::virtual_accumulator()) = ptr::null_mut();
        }
        CompactInterpreterFrameState::for_each_value(
            MergePointInterpreterFrameState::frame_state(state),
            unit,
            move |value: *mut ValueNode, reg: Register| {
                *RegisterFrameArray::index_mut(&raw mut (*this).frame, reg) = value;
            },
        );
        if preserve_known_node_aspects {
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(MergePointInterpreterFrameState::clone_known_node_aspects(state)).0,
            );
        } else {
            // Move "what we know" across without copying -- we can safely mutate it
            // now, as we won't be entering this merge point again.
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(MergePointInterpreterFrameState::take_known_node_aspects(state)).0,
            );
        }
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn make(
        info: *const MaglevCompilationUnit,
        state: *const InterpreterFrameState,
        merge_offset: i32,
        predecessor_count: i32,
        predecessor: *mut BasicBlock,
        liveness: *const BytecodeLivenessState,
        context_scope_info: ContextScopeInfo,
    ) -> *mut Self {
        let merge_state = Zone::make_merge_point_interpreter_frame_state(
            MaglevCompilationUnit::zone(info),
            info,
            merge_offset,
            predecessor_count,
            1,
            Zone::allocate_array::<*mut BasicBlock>(MaglevCompilationUnit::zone(info), predecessor_count as usize),
            BasicBlockType::Default,
            liveness,
            context_scope_info,
        );
        let mut i: i32 = 0;
        let i = &raw mut i;
        CompactInterpreterFrameState::for_each_value_mut(
            &raw mut (*merge_state).frame_state,
            info,
            move |entry: *mut *mut ValueNode, reg: Register| {
                *entry = (*state).get(reg);
                // Initialise the alternatives list and cache the alternative
                // representations of the node.
                let per_predecessor_alternatives = (*merge_state).per_predecessor_alternatives.offset(*i as isize);
                ThreadedListBase::construct(per_predecessor_alternatives);
                ThreadedListBase::add(
                    per_predecessor_alternatives,
                    Zone::make(
                        MaglevCompilationUnit::zone(info),
                        MergePointInterpreterFrameStateAlternatives::new(KnownNodeAspects::try_get_info_for(
                            (*state).known_node_aspects(),
                            *entry,
                        )),
                    ),
                );
                *i = (*i).wrapping_add(1);
            },
        );
        *(*merge_state).predecessors.add(0) = predecessor;
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*merge_state).known_node_aspects,
            &mut rt::scoped(KnownNodeAspects::clone((*state).known_node_aspects())).0,
        );
        (*merge_state).context_scope_info = context_scope_info;
        merge_state
    }

    pub unsafe fn set_context_scope_info(this: *mut Self, scope_info: ContextScopeInfo) {
        if V8_FLAGS.trace_maglev_scope_info.to_value() {
            if scope_info.has_value() {
                print_str(
                    ostream::shl_i32(
                        print_str(
                            print_object_ref(
                                print_str(cout.p(), c"  [ScopeInfo] set_context_scope_info: ".as_ptr()),
                                scope_info.value().base.base,
                            ),
                            c" at merge point ".as_ptr(),
                        ),
                        Self::merge_offset(this),
                    ),
                    c"\n".as_ptr(),
                );
            } else {
                print_str(
                    ostream::shl_i32(
                        print_str(cout.p(), c"  [ScopeInfo] set_context_scope_info: <empty> at merge point ".as_ptr()),
                        Self::merge_offset(this),
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
        (*this).context_scope_info = scope_info;
    }

    pub unsafe fn set_is_resumable_loop(this: *mut Self, graph: *mut Graph) {
        Graph::set_may_have_unreachable_blocks(graph, true);
        (*this).bitfield = <BitField<bool, 2, 1>>::update::<
            { <BitField<bool, 2, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_2 },
            0,
        >((*this).bitfield, true);
    }

    pub unsafe fn new_for_loop(
        info: *const MaglevCompilationUnit,
        is_inline: bool,
        graph: *mut Graph,
        merge_offset: i32,
        predecessor_count: i32,
        liveness: *const BytecodeLivenessState,
        loop_info: *const LoopInfo,
        has_been_peeled: bool,
    ) -> *mut LoopMergePointInterpreterFrameState {
        let state = Zone::make_loop_merge_point_interpreter_frame_state(
            MaglevCompilationUnit::zone(info),
            info,
            merge_offset,
            predecessor_count,
            0,
            Zone::allocate_array::<*mut BasicBlock>(MaglevCompilationUnit::zone(info), predecessor_count as usize),
            liveness,
        );
        (*state).base.bitfield = <BitField<bool, 3, 1>>::update::<
            { <BitField<bool, 3, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_3 },
            0,
        >((*state).base.bitfield, has_been_peeled);
        if LoopInfo::resumable(loop_info) && !is_inline && !Graph::is_osr(graph) {
            // Note that inlined and OSR'd loops are never resumable:
            //
            //  - for generators, we only inline the part of the function that sets up
            //  the generator, which suspends right away without ever reaching any loop
            //  (which means that even if the generator function did contain resumable
            //  loops, they are now unreachable).
            //
            //  - for async functions, suspending is done with suspend_generator, but
            //  once inlined it actually just returns a Promise to the caller, which
            //  will take care of awaiting this Promise, which will resume in a
            //  non-inlined version of the function.
            //
            //  - for OSR, we can never enter the OSR'd code via a resume path (we only
            //  enter via the OSR loop header from the interpreter). Therefore, all
            //  resume blocks are dead and not built, and we don't need to treat loops
            //  as resumable (which would unnecessarily clear registers).
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*state).base.known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::make(Graph::kna_pool(graph))).0,
            );
            Self::set_is_resumable_loop(state as *mut Self, graph);
        }
        let assignments = LoopInfo::assignments(loop_info);
        let frame_state = &raw mut (*state).base.frame_state;
        let mut i: i32 = 0;
        let i = &raw mut i;
        CompactInterpreterFrameState::for_each_parameter_mut(
            frame_state,
            info,
            move |entry: *mut *mut ValueNode, reg: Register| {
                *entry = ptr::null_mut();
                if BytecodeLoopAssignments::contains_parameter(assignments, reg.to_parameter_index()) {
                    *entry = Self::new_loop_phi(state as *mut Self, MaglevCompilationUnit::zone(info), reg);
                } else if Self::is_resumable_loop(state as *const Self) {
                    // Copy initial values out of the graph parameters. Resumable loops
                    // are never inlined, so those are the function's own parameters.
                    rt::dcheck!(!is_inline);
                    *entry = *ZoneVector::index_mut(Graph::parameters(graph), reg.to_parameter_index() as usize);
                    // Initialise the alternatives list for this value.
                    ThreadedListBase::construct((*state).base.per_predecessor_alternatives.offset(*i as isize));
                    // DCHECK(entry->Is<InitialValue>());
                }
                *i = (*i).wrapping_add(1);
            },
        );
        *CompactInterpreterFrameState::context_mut(frame_state, info) = ptr::null_mut();
        if Self::is_resumable_loop(state as *const Self) {
            // While contexts are always the same at specific locations, resumable loops
            // do have different nodes to set the context across resume points. Create a
            // phi for them.
            let context_phi =
                Self::new_loop_phi(state as *mut Self, MaglevCompilationUnit::zone(info), Register::current_context());
            *CompactInterpreterFrameState::context_mut(frame_state, info) = context_phi;
        }
        CompactInterpreterFrameState::for_each_local_mut(
            frame_state,
            info,
            move |entry: *mut *mut ValueNode, reg: Register| {
                *entry = ptr::null_mut();
                if BytecodeLoopAssignments::contains_local(assignments, reg.index()) {
                    *entry = Self::new_loop_phi(state as *mut Self, MaglevCompilationUnit::zone(info), reg);
                }
            },
        );
        rt::dcheck!(!BytecodeLivenessState::accumulator_is_live(CompactInterpreterFrameState::liveness(frame_state)));
        state
    }

    pub unsafe fn new_for_peel(
        info: *const MaglevCompilationUnit,
        template_state: *const Self,
        predecessors: *mut *mut BasicBlock,
        predecessor_count: i32,
    ) -> *mut Self {
        rt::dcheck!(predecessor_count >= 1);
        let state = Zone::make_merge_point_interpreter_frame_state(
            MaglevCompilationUnit::zone(info),
            info,
            Self::merge_offset(template_state),
            predecessor_count,
            predecessor_count,
            predecessors,
            BasicBlockType::Default,
            CompactInterpreterFrameState::liveness(&raw const (*template_state).frame_state),
            (*template_state).context_scope_info,
        );
        CompactInterpreterFrameState::for_each_value_mut(
            &raw mut (*state).frame_state,
            info,
            move |dst: *mut *mut ValueNode, reg: Register| {
                *dst = CompactInterpreterFrameState::get_value_of(&raw const (*template_state).frame_state, reg, info);
            },
        );
        if !eq_unique_ptr((*template_state).known_node_aspects, ptr::null_mut()) {
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*state).known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::clone((*template_state).known_node_aspects.arrow())).0,
            );
        }
        state
    }

    pub unsafe fn new_for_catch_block(
        unit: *const MaglevCompilationUnit,
        liveness: *const BytecodeLivenessState,
        handler_offset: i32,
        was_used: bool,
        context_register: Register,
        graph: *mut Graph,
        context_scope_info: ContextScopeInfo,
    ) -> *mut Self {
        let zone = MaglevCompilationUnit::zone(unit);
        let state = Zone::make_merge_point_interpreter_frame_state(
            zone,
            unit,
            handler_offset,
            0,
            0,
            ptr::null_mut(),
            if was_used { BasicBlockType::ExceptionHandlerStart } else { BasicBlockType::UnusedExceptionHandlerStart },
            liveness,
            context_scope_info,
        );
        let frame_state = &raw mut (*state).frame_state;
        // If the accumulator is live, the ExceptionPhi associated to it is the
        // first one in the block. That ensures it gets kReturnValue0 in the
        // register allocator. See
        // StraightForwardRegisterAllocator::allocate_registers.
        if BytecodeLivenessState::accumulator_is_live(CompactInterpreterFrameState::liveness(frame_state)) {
            *CompactInterpreterFrameState::accumulator_mut(frame_state, unit) =
                Self::new_exception_phi(state, zone, Register::virtual_accumulator());
        }
        CompactInterpreterFrameState::for_each_register(
            frame_state,
            unit,
            |entry: *mut *mut ValueNode, reg: Register| {
                *entry = ptr::null_mut();
            },
        );
        *(*state).catch_block_context_register_value() = context_register;
        state
    }

    pub unsafe fn construct(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut BasicBlock,
        type_: BasicBlockType,
        liveness: *const BytecodeLivenessState,
        context_scope_info: ContextScopeInfo,
    ) {
        (*this).unit = info;
        (*this).predecessor_count = predecessor_count as u32;
        (*this).predecessors_so_far = predecessors_so_far as u32;
        (*this).bitfield = <BitField<BasicBlockType, 0, 2>>::encode(type_)
            | <BitField<bool, 4, 1>>::encode::<{ BIT_FIELD_SHIFT_4 }>(MaglevCompilationUnit::is_inline(info));
        (*this).merge_offset = merge_offset;
        (*this).predecessors = predecessors;
        ThreadedListBase::construct(&raw mut (*this).phis);
        (*this).frame_state = CompactInterpreterFrameState::new(info, liveness);
        (*this).known_node_aspects = unique_ptr::from_mutrtcvoid(ptr::null_mut());
        (*this).context_scope_info = context_scope_info;
        (*this).per_predecessor_alternatives =
            if matches!(type_, BasicBlockType::ExceptionHandlerStart | BasicBlockType::UnusedExceptionHandlerStart) {
                ptr::null_mut()
            } else {
                Zone::allocate_array::<ThreadedListBase<MergePointInterpreterFrameStateAlternatives>>(
                    MaglevCompilationUnit::zone(info),
                    CompactInterpreterFrameState::size(&raw const (*this).frame_state, info),
                )
            };
        (*this).register_state = ptr::null_mut();
    }
}

pub unsafe fn print_before_merge(
    graph: *mut Graph,
    is_tracing: bool,
    current_value: *mut ValueNode,
    unmerged_value: *mut ValueNode,
    reg: Register,
    kna: *const KnownNodeAspects,
) {
    if !is_tracing {
        return;
    }
    rt::object!(logger = TraceLogger::construct(&rt::scoped(Tracer::new(Graph::compilation_info(graph))).0));
    {
        rt::temp!(t, string);
        TraceLogger::shl_i8(
            TraceLogger::shl_2::<*const PrintNodeLabel>(
                TraceLogger::shl_i8(
                    TraceLogger::shl_string(TraceLogger::shl_i8(logger, rt::literal(b"  \0")), {
                        Register::to_string(t.p(), &raw const reg);
                        t.live()
                    }),
                    rt::literal(b": \0"),
                ),
                &PrintNodeLabel::new(&raw const (*current_value).base.base),
            ),
            rt::literal(b"<\0"),
        );
    }
    if !kna.is_null() && !current_value.is_null() {
        let cur_info = KnownNodeAspects::try_get_info_for(kna, current_value);
        if !cur_info.is_null() {
            TraceLogger::shl_2::<*const NodeType>(logger, &NodeInfo::type_(cur_info));
            if NodeInfo::possible_maps_are_known(cur_info) {
                TraceLogger::shl(
                    TraceLogger::shl_i8(logger, rt::literal(b" \0")),
                    (*NodeInfo::possible_maps(cur_info)).size(),
                );
            }
        }
    }
    TraceLogger::shl_i8(
        TraceLogger::shl_2::<*const PrintNodeLabel>(
            TraceLogger::shl_i8(logger, rt::literal(b"> <- \0")),
            &PrintNodeLabel::new(&raw const (*unmerged_value).base.base),
        ),
        rt::literal(b"<\0"),
    );
    if !kna.is_null() && !current_value.is_null() {
        let in_info = KnownNodeAspects::try_get_info_for(kna, unmerged_value);
        if !in_info.is_null() {
            TraceLogger::shl_2::<*const NodeType>(logger, &NodeInfo::type_(in_info));
            if NodeInfo::possible_maps_are_known(in_info) {
                TraceLogger::shl(
                    TraceLogger::shl_i8(logger, rt::literal(b" \0")),
                    (*NodeInfo::possible_maps(in_info)).size(),
                );
            }
        }
    }
    TraceLogger::shl_i8(logger, rt::literal(b">\0"));
}

pub unsafe fn print_after_merge(
    graph: *mut Graph,
    is_tracing: bool,
    merged_value: *mut ValueNode,
    kna: *const KnownNodeAspects,
) {
    if !is_tracing {
        return;
    }
    rt::object!(logger = TraceLogger::construct(&rt::scoped(Tracer::new(Graph::compilation_info(graph))).0));
    TraceLogger::shl_i8(
        TraceLogger::shl_2::<*const PrintNode>(
            TraceLogger::shl_i8(
                TraceLogger::shl_2::<*const PrintNodeLabel>(
                    TraceLogger::shl_i8(logger, rt::literal(b" => \0")),
                    &PrintNodeLabel::new(&raw const (*merged_value).base.base),
                ),
                rt::literal(b": \0"),
            ),
            &PrintNode::new(&raw const (*merged_value).base.base, false, false),
        ),
        rt::literal(b"<\0"),
    );
    if !kna.is_null() {
        let out_info = KnownNodeAspects::try_get_info_for(kna, merged_value);
        if !out_info.is_null() {
            TraceLogger::shl_2::<*const NodeType>(logger, &NodeInfo::type_(out_info));
            if NodeInfo::possible_maps_are_known(out_info) {
                TraceLogger::shl(
                    TraceLogger::shl_i8(logger, rt::literal(b" \0")),
                    (*NodeInfo::possible_maps(out_info)).size(),
                );
            }
        }
    }
    TraceLogger::shl_i8(logger, rt::literal(b">\0"));
}

impl MergePointInterpreterFrameState {
    pub unsafe fn merge_phis(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        unmerged: *mut InterpreterFrameState,
        predecessor: *mut BasicBlock,
        optimistic_loop_phis: bool,
    ) {
        let mut i: i32 = 0;
        let i = &raw mut i;
        CompactInterpreterFrameState::for_each_value_mut(
            &raw mut (*this).frame_state,
            compilation_unit,
            move |value: *mut *mut ValueNode, reg: Register| {
                print_before_merge(
                    graph,
                    is_tracing,
                    *value,
                    (*unmerged).get(reg),
                    reg,
                    (*this).known_node_aspects.get(),
                );
                *value = Self::merge_value(
                    this,
                    graph,
                    reg,
                    InterpreterFrameState::known_node_aspects_mut(unmerged),
                    *value,
                    (*unmerged).get(reg),
                    (*this).per_predecessor_alternatives.offset(*i as isize),
                    optimistic_loop_phis,
                );
                print_after_merge(graph, is_tracing, *value, (*this).known_node_aspects.get());
                *i = (*i).wrapping_add(1);
            },
        );
    }

    pub unsafe fn initialize_loop(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        unmerged: *mut InterpreterFrameState,
        predecessor: *mut BasicBlock,
        context_scope_info: ContextScopeInfo,
        optimistic_initial_state: bool,
        loop_effects: *mut LoopEffects,
    ) {
        rt::dcheck!(Self::is_unmerged_loop(this));
        (*this).context_scope_info = context_scope_info;
        // DCHECK_IMPLIES(optimistic_initial_state, v8_flags.maglev_optimistic_peeled_loops);
        rt::dcheck!((*this).predecessor_count > 1);
        rt::dcheck!((*this).predecessors_so_far == 0);
        *(*this).predecessors.offset((*this).predecessors_so_far as isize) = predecessor;
        // DCHECK_NULL(known_node_aspects);
        rt::dcheck!(Self::is_unmerged_loop(this));
        rt::dcheck!((*this).predecessors_so_far == 0);
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*this).known_node_aspects,
            &mut rt::scoped(KnownNodeAspects::clone_for_loop_header(
                InterpreterFrameState::known_node_aspects_mut(unmerged),
                optimistic_initial_state,
                loop_effects,
            ))
            .0,
        );
        LoopMergePointInterpreterFrameState::initialize_loop_effect_epoch(
            Self::as_loop_header(this),
            (*this).known_node_aspects.deref(),
        );
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_i8(
                    TraceLogger::shl_3::<*const i8, _>(
                        TraceLogger::shl_i8(
                            TraceLogger::shl_2(t_2.live(), TraceColor::INFO),
                            rt::literal(b"Initializing \0"),
                        ),
                        if optimistic_initial_state { c"optimistic ".as_ptr() } else { rt::EMPTY.as_ptr() },
                    ),
                    rt::literal(b"loop state...\0"),
                );
            }
        }
        Self::merge_phis(this, graph, is_tracing, compilation_unit, unmerged, predecessor, optimistic_initial_state);
        (*this).predecessors_so_far = 1;
    }

    pub unsafe fn initialize_with_basic_block(this: *mut Self, block: *mut BasicBlock) {
        let mut begin = ThreadedListBase::begin_mut(&raw mut (*this).phis);
        let end = ThreadedListBase::end_mut(&raw mut (*this).phis);
        while !begin.eq(end) {
            let phi = *ThreadedListBaseIterator::deref(&raw mut begin);
            NodeBase::set_owner(&raw mut (*phi).base.base, block);
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
    }

    /// Merges an unmerged framestate with a possibly merged framestate into |this|
    /// framestate.
    pub unsafe fn merge(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        unmerged: *mut InterpreterFrameState,
        predecessor: *mut BasicBlock,
        context_scope_info: ContextScopeInfo,
    ) {
        rt::dcheck!((*this).predecessor_count > 1);
        check_lt_2!(
            (*this).predecessors_so_far,
            (*this).predecessor_count,
            c"predecessors_so_far_ < predecessor_count_"
        );
        *(*this).predecessors.offset((*this).predecessors_so_far as isize) = predecessor;
        if eq_unique_ptr((*this).known_node_aspects, ptr::null_mut()) {
            Self::initialize_loop(
                this,
                graph,
                is_tracing,
                compilation_unit,
                unmerged,
                predecessor,
                context_scope_info,
                false,
                ptr::null_mut(),
            );
            return;
        }
        if !Self::has_context_scope_info(this) {
            Self::set_context_scope_info(this, context_scope_info);
        }
        KnownNodeAspects::merge(
            (*this).known_node_aspects.arrow(),
            InterpreterFrameState::known_node_aspects_mut(unmerged),
            Graph::zone(graph),
        );
        if is_tracing {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(Graph::compilation_info(graph));
                    t.live()
                });
                TraceLogger::shl_i8(TraceLogger::shl_2(t_2.live(), TraceColor::INFO), rt::literal(b"Merging...\0"));
            }
            Self::print_virtual_objects(this, Graph::compilation_info(graph), *(*unmerged).virtual_objects());
        }
        Self::merge_phis(
            this,
            graph,
            is_tracing,
            compilation_unit,
            unmerged,
            predecessor,
            /* optimistic_loop_phis= */ false,
        );
        (*this).predecessors_so_far = (*this).predecessors_so_far.wrapping_add(1);
        rt::dcheck!((*this).predecessors_so_far <= (*this).predecessor_count);
    }
}

impl LoopMergePointInterpreterFrameState {
    /// Merges an unmerged framestate with a possibly merged framestate into |this|
    /// framestate.
    pub unsafe fn merge_loop(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        loop_end_state: *mut InterpreterFrameState,
        loop_end_block: *mut BasicBlock,
        backedge_deopt_frame: *mut DeoptFrame,
    ) {
        // This should be the last predecessor we try to merge.
        rt::dcheck!((*this).base.predecessors_so_far == (*this).base.predecessor_count.wrapping_sub(1));
        rt::dcheck!(MergePointInterpreterFrameState::is_unmerged_loop(this as *const MergePointInterpreterFrameState));
        *(*this).base.predecessors.offset((*this).base.predecessor_count.wrapping_sub(1) as isize) = loop_end_block;
        if !MergePointInterpreterFrameState::is_resumable_loop(this as *const MergePointInterpreterFrameState)
            && (MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph))
                || (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).is_non_eager_inlining_enabled)
        {
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).backedge_known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::clone(InterpreterFrameState::known_node_aspects_mut(loop_end_state)))
                    .0,
            );
        }
        (*this).backedge_deopt_frame = backedge_deopt_frame;
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_i8(
                    TraceLogger::shl_2(t_2.live(), TraceColor::INFO),
                    rt::literal(b"Merging loop backedge...\0"),
                );
            }
        }
        CompactInterpreterFrameState::for_each_value_mut_2(
            &raw mut (*this).base.frame_state,
            compilation_unit,
            move |value: *mut ValueNode, reg: Register| {
                print_before_merge(
                    graph,
                    is_tracing,
                    value,
                    (*loop_end_state).get(reg),
                    reg,
                    (*this).base.known_node_aspects.get(),
                );
                MergePointInterpreterFrameState::merge_loop_value(
                    this as *mut MergePointInterpreterFrameState,
                    graph,
                    is_tracing,
                    reg,
                    InterpreterFrameState::known_node_aspects_mut(loop_end_state),
                    value,
                    (*loop_end_state).get(reg),
                );
                print_after_merge(graph, is_tracing, value, (*this).base.known_node_aspects.get());
            },
        );
        (*this).base.predecessors_so_far = (*this).base.predecessors_so_far.wrapping_add(1);
        rt::dcheck!((*this).base.predecessors_so_far == (*this).base.predecessor_count);
        // Non-optimistic loops already transferred known_node_aspects to the loop
        // header block via take_known_node_aspects() in process_merge_point.
        // DCHECK_NULL(known_node_aspects);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Merges a frame-state that might not be mergable, in which case we need to
    /// re-compile the loop again. Calls FinishBlock only if the merge succeeded.
    pub unsafe fn try_merge_loop(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        graph: *mut Graph,
        is_tracing: bool,
        compilation_unit: *mut MaglevCompilationUnit,
        loop_end_state: *mut InterpreterFrameState,
        finish_block: *const function_2<*mut BasicBlock>,
        backedge_deopt_frame: *mut DeoptFrame,
    ) -> bool {
        // This should be the last predecessor we try to merge.
        rt::dcheck!((*this).base.predecessors_so_far == (*this).base.predecessor_count.wrapping_sub(1));
        rt::dcheck!(MergePointInterpreterFrameState::is_unmerged_loop(this as *const MergePointInterpreterFrameState));
        // DCHECK_NOT_NULL(known_node_aspects);
        // DCHECK(v8_flags.maglev_optimistic_peeled_loops);
        // TODO(olivf): This could be done faster by consulting loop_effects
        if !KnownNodeAspects::is_compatible_with_loop_header(
            InterpreterFrameState::known_node_aspects_mut(loop_end_state),
            (*this).base.known_node_aspects.deref(),
        ) {
            let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
            if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
                {
                    rt::temp!(t, Tracer);
                    rt::temp!(t_2, TraceLogger);
                    TraceLogger::construct(t_2.p(), {
                        *t.p() = Tracer::new(info);
                        t.live()
                    });
                    TraceLogger::shl_i8(
                        TraceLogger::shl_2(t_2.live(), TraceColor::Red),
                        rt::literal(b"Merging failed, peeling loop instead... \0"),
                    );
                }
            }
            return false;
        }
        let mut phis_can_merge = true;
        CompactInterpreterFrameState::for_each_value_mut_2(&raw mut (*this).base.frame_state, compilation_unit, {
            let phis_can_merge = &raw mut phis_can_merge;
            move |value: *mut ValueNode, reg: Register| {
                if !NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(&raw const (*value).base.base) {
                    return;
                }
                let phi = NodeBase::cast_mut::<Phi>(&raw mut (*value).base.base);
                if !Phi::is_loop_phi(phi) {
                    return;
                }
                if Phi::merge_state_mut(phi) != this as *mut MergePointInterpreterFrameState {
                    return;
                }
                let old_type = KnownNodeAspects::get_type_unchecked(
                    (*this).base.known_node_aspects.arrow(),
                    broker,
                    phi as *mut ValueNode,
                );
                if old_type != node_type::UNKNOWN {
                    let new_type = KnownNodeAspects::get_type_unchecked(
                        InterpreterFrameState::known_node_aspects_mut(loop_end_state),
                        broker,
                        (*loop_end_state).get(reg),
                    );
                    // TODO(428667907): Ideally we should bail out early for the kNone type.
                    if !node_type_is(new_type, old_type, NodeTypeIsVariant::AllowNone) {
                        if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                            {
                                rt::temp!(t, Tracer);
                                rt::temp!(t_2, TraceLogger);
                                TraceLogger::construct(t_2.p(), {
                                    *t.p() = Tracer::new(MaglevCompilationUnit::info(compilation_unit));
                                    t.live()
                                });
                                TraceLogger::shl(
                                    TraceLogger::shl_i8(
                                        TraceLogger::shl_2(
                                            TraceLogger::shl_i8(
                                                TraceLogger::shl_2(
                                                    TraceLogger::shl_i8(t_2.live(), rt::literal(b"Cannot merge \0")),
                                                    &raw const new_type,
                                                ),
                                                rt::literal(b" into \0"),
                                            ),
                                            &raw const old_type,
                                        ),
                                        rt::literal(b" for r\0"),
                                    ),
                                    reg.index(),
                                );
                            }
                        }
                        *phis_can_merge = false;
                    }
                }
            }
        });
        if !phis_can_merge {
            return false;
        }
        if !MergePointInterpreterFrameState::is_resumable_loop(this as *const MergePointInterpreterFrameState)
            && (MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph))
                || (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).is_non_eager_inlining_enabled)
        {
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).backedge_known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::clone(InterpreterFrameState::known_node_aspects_mut(loop_end_state)))
                    .0,
            );
        }
        (*this).backedge_deopt_frame = backedge_deopt_frame;
        let loop_end_block = function_2::call(finish_block);
        let input = (*this).base.predecessor_count.wrapping_sub(1) as i32;
        BasicBlock::set_predecessor_id(loop_end_block, input);
        *(*this).base.predecessors.offset(input as isize) = loop_end_block;
        let info = MaglevCompilationUnit::info(compilation_unit) as *const MaglevCompilationInfo;
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_i8(
                    TraceLogger::shl_2(t_2.live(), TraceColor::Red),
                    rt::literal(b"Next peeling not needed due to compatible state.\0"),
                );
            }
        }
        CompactInterpreterFrameState::for_each_value_mut_2(
            &raw mut (*this).base.frame_state,
            compilation_unit,
            move |value: *mut ValueNode, reg: Register| {
                print_before_merge(
                    graph,
                    is_tracing,
                    value,
                    (*loop_end_state).get(reg),
                    reg,
                    (*this).base.known_node_aspects.get(),
                );
                MergePointInterpreterFrameState::merge_loop_value(
                    this as *mut MergePointInterpreterFrameState,
                    graph,
                    is_tracing,
                    reg,
                    InterpreterFrameState::known_node_aspects_mut(loop_end_state),
                    value,
                    (*loop_end_state).get(reg),
                );
                print_after_merge(graph, is_tracing, value, (*this).base.known_node_aspects.get());
            },
        );
        (*this).base.predecessors_so_far = (*this).base.predecessors_so_far.wrapping_add(1);
        rt::dcheck!((*this).base.predecessors_so_far == (*this).base.predecessor_count);
        MergePointInterpreterFrameState::clear_known_node_aspects(this as *mut MergePointInterpreterFrameState);
        true
    }
}

impl MergePointInterpreterFrameState {
    /// Merges an unmerged framestate into a possibly merged framestate at the
    /// start of the target catchblock.
    pub unsafe fn merge_throw(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        handler_frame: *const InterpreterFrameState,
        known_node_aspects: *const KnownNodeAspects,
        handler_unit: *const MaglevCompilationUnit,
    ) {
        // We don't count total predecessors on exception handlers, but we do want to
        // special case the first predecessor so we do count predecessors_so_far
        rt::dcheck!((*this).predecessor_count == 0);
        rt::dcheck!(Self::is_exception_handler(this));
        let info = MaglevCompilationUnit::info(handler_unit) as *const MaglevCompilationInfo;
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_ptr(
                    TraceLogger::shl_i8(
                        TraceLogger::shl_2(t_2.live(), TraceColor::INFO),
                        rt::literal(b"Merging into exception handler @\0"),
                    ),
                    this,
                );
            }
        }
        Self::print_virtual_objects(this, info, *KnownNodeAspects::virtual_objects(known_node_aspects));
        if eq_unique_ptr((*this).known_node_aspects, ptr::null_mut()) {
            rt::dcheck!((*this).predecessors_so_far == 0);
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).known_node_aspects,
                &mut rt::scoped(KnownNodeAspects::clone(known_node_aspects)).0,
            );
        } else {
            KnownNodeAspects::merge((*this).known_node_aspects.arrow(), known_node_aspects, Graph::zone(graph));
        }
        CompactInterpreterFrameState::for_each_parameter_mut(
            &raw mut (*this).frame_state,
            handler_unit,
            move |value: *mut *mut ValueNode, reg: Register| {
                print_before_merge(
                    graph,
                    is_tracing,
                    *value,
                    (*handler_frame).get(reg),
                    reg,
                    (*this).known_node_aspects.get(),
                );
                *value = Self::merge_value(
                    this,
                    graph,
                    reg,
                    known_node_aspects,
                    *value,
                    (*handler_frame).get(reg),
                    ptr::null_mut(),
                    false,
                );
                print_after_merge(graph, is_tracing, *value, (*this).known_node_aspects.get());
            },
        );
        CompactInterpreterFrameState::for_each_local_mut(
            &raw mut (*this).frame_state,
            handler_unit,
            move |value: *mut *mut ValueNode, reg: Register| {
                print_before_merge(
                    graph,
                    is_tracing,
                    *value,
                    (*handler_frame).get(reg),
                    reg,
                    (*this).known_node_aspects.get(),
                );
                *value = Self::merge_value(
                    this,
                    graph,
                    reg,
                    known_node_aspects,
                    *value,
                    (*handler_frame).get(reg),
                    ptr::null_mut(),
                    false,
                );
                print_after_merge(graph, is_tracing, *value, (*this).known_node_aspects.get());
            },
        );
        // Pick out the context value from the incoming registers.
        // TODO(leszeks): This should be the same for all incoming states, but we lose
        // the identity for generator-restored context. If generator value restores
        // were handled differently, we could avoid emitting a Phi here.
        let context = CompactInterpreterFrameState::context_mut(&raw mut (*this).frame_state, handler_unit);
        print_before_merge(
            graph,
            is_tracing,
            *context,
            (*handler_frame).get(*(*this).catch_block_context_register_value()),
            *(*this).catch_block_context_register_value(),
            (*this).known_node_aspects.get(),
        );
        *context = Self::merge_value(
            this,
            graph,
            *(*this).catch_block_context_register_value(),
            known_node_aspects,
            *context,
            (*handler_frame).get(*(*this).catch_block_context_register_value()),
            ptr::null_mut(),
            false,
        );
        print_after_merge(graph, is_tracing, *context, (*this).known_node_aspects.get());
        (*this).predecessors_so_far = (*this).predecessors_so_far.wrapping_add(1);
    }
}

pub unsafe fn from_int32_to_tagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    rt::dcheck!(ValueNode::is_int32(value));
    rt::dcheck!(!NodeBase::is_conversion(&raw const (*value).base.base));
    if NodeBase::is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(&raw const (*value).base.base) {
        let constant = Int32Constant::value(NodeBase::cast_mut::<Int32Constant>(&raw mut (*value).base.base));
        if Smi::is_valid(constant) {
            return &raw mut (*Graph::get_smi_constant(graph, constant)).base.base.base.base;
        }
    }
    let tagged: *mut ValueNode =
        if NodeBase::is::<{ NodeBase::OPCODE_OF_STRING_LENGTH as u16 }>(&raw const (*value).base.base)
            || NodeBase::is::<{ NodeBase::OPCODE_OF_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT as u16 }>(
                &raw const (*value).base.base,
            )
        {
            const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32, "String length must fit into a Smi") };
            NodeBase::make::<UnsafeSmiTagInt32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }>(
                Graph::zone(graph),
                initializer_list::of(&[value]),
            ) as *mut ValueNode
        } else if node_type_is_smi(node_type, NodeTypeIsVariant::AllowNone) {
            // For known Smis, we can tag without a check.
            NodeBase::make::<UnsafeSmiTagInt32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }>(
                Graph::zone(graph),
                initializer_list::of(&[value]),
            ) as *mut ValueNode
        } else {
            NodeBase::make_number_conversion_mode::<Int32ToNumber, { NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>(
                Graph::zone(graph),
                initializer_list::of(&[value]),
                &mut NumberConversionMode::CanonicalizeSmi,
            ) as *mut ValueNode
        };
    ZoneVector::push_back(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn from_uint32_to_tagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    rt::dcheck!(ValueNode::is_uint32(value));
    rt::dcheck!(!NodeBase::is_conversion(&raw const (*value).base.base));
    let tagged: *mut ValueNode = if node_type_is_smi(node_type, NodeTypeIsVariant::AllowNone) {
        NodeBase::make::<UnsafeSmiTagUint32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32 as u16 }>(
            Graph::zone(graph),
            initializer_list::of(&[value]),
        ) as *mut ValueNode
    } else {
        NodeBase::make::<Uint32ToNumber, 8, { NodeBase::OPCODE_OF_UINT32_TO_NUMBER as u16 }>(
            Graph::zone(graph),
            initializer_list::of(&[value]),
        ) as *mut ValueNode
    };
    ZoneVector::push_back(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn from_int_ptr_to_tagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    rt::dcheck!(matches!(
        NodeBase::properties(&raw const (*value).base.base).value_representation(),
        ValueRepresentation::IntPtr
    ));
    rt::dcheck!(!NodeBase::is_conversion(&raw const (*value).base.base));
    let tagged = NodeBase::make::<IntPtrToNumber, 8, { NodeBase::OPCODE_OF_INT_PTR_TO_NUMBER as u16 }>(
        Graph::zone(graph),
        initializer_list::of(&[value]),
    ) as *mut ValueNode;
    ZoneVector::push_back(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn from_float64_to_tagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    rt::dcheck!(ValueNode::is_float64(value));
    rt::dcheck!(!NodeBase::is_conversion(&raw const (*value).base.base));
    // Create a tagged version, and insert it at the end of the predecessor.
    let tagged = NodeBase::make_number_conversion_mode::<
        Float64ToTagged,
        { NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED as u16 },
    >(Graph::zone(graph), initializer_list::of(&[value]), &mut NumberConversionMode::CanonicalizeSmi)
        as *mut ValueNode;
    ZoneVector::push_back(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn from_holey_float64_to_tagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    rt::dcheck!(ValueNode::is_holey_float64(value));
    rt::dcheck!(!NodeBase::is_conversion(&raw const (*value).base.base));
    // Create a tagged version, and insert it at the end of the predecessor.
    let tagged = NodeBase::make_number_conversion_mode::<
        HoleyFloat64ToTagged,
        { NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED as u16 },
    >(Graph::zone(graph), initializer_list::of(&[value]), &mut NumberConversionMode::CanonicalizeSmi)
        as *mut ValueNode;
    ZoneVector::push_back(BasicBlock::nodes(predecessor), &mut (tagged as *mut Node));
    NodeBase::set_owner(&raw mut (*tagged).base.base, predecessor);
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node(Graph::graph_labeller(graph), &raw const (*tagged).base.base);
    }
    tagged
}

pub unsafe fn non_tagged_to_tagged(
    graph: *mut Graph,
    node_type: NodeType,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    match NodeBase::properties(&raw const (*value).base.base).value_representation() {
        ValueRepresentation::Tagged => unreachable!(),
        ValueRepresentation::Int32 => from_int32_to_tagged(graph, node_type, value, predecessor),
        ValueRepresentation::Uint32 => from_uint32_to_tagged(graph, node_type, value, predecessor),
        ValueRepresentation::IntPtr => from_int_ptr_to_tagged(graph, node_type, value, predecessor),
        ValueRepresentation::Float64 => from_float64_to_tagged(graph, node_type, value, predecessor),
        ValueRepresentation::HoleyFloat64 => from_holey_float64_to_tagged(graph, node_type, value, predecessor),
        ValueRepresentation::None | ValueRepresentation::RawPtr => unreachable!(),
    }
}

pub unsafe fn ensure_tagged(
    graph: *mut Graph,
    known_node_aspects: *const KnownNodeAspects,
    value: *mut ValueNode,
    predecessor: *mut BasicBlock,
) -> *mut ValueNode {
    if ValueNode::is_tagged(value) {
        return value;
    }
    let info = KnownNodeAspects::try_get_info_for(known_node_aspects, value);
    if !info.is_null() {
        let alt = AlternativeNodes::tagged(NodeInfo::alternative(info));
        if !alt.is_null() {
            return alt;
        }
    }
    non_tagged_to_tagged(
        graph,
        if !info.is_null() { NodeInfo::type_(info) } else { node_type::UNKNOWN },
        value,
        predecessor,
    )
}

impl MergePointInterpreterFrameState {
    pub unsafe fn alternative_type(
        this: *mut Self,
        alt: *const MergePointInterpreterFrameStateAlternatives,
    ) -> NodeType {
        if alt.is_null() {
            return node_type::UNKNOWN;
        }
        MergePointInterpreterFrameStateAlternatives::node_type(alt)
    }

    pub unsafe fn merge_value(
        this: *mut Self,
        graph: *mut Graph,
        mut owner: Register,
        unmerged_aspects: *const KnownNodeAspects,
        merged: *mut ValueNode,
        mut unmerged: *mut ValueNode,
        per_predecessor_alternatives: *mut ThreadedListBase<MergePointInterpreterFrameStateAlternatives>,
        optimistic_loop_phis: bool,
    ) -> *mut ValueNode {
        // If the merged node is null, this is a pre-created loop header merge
        // frame will null values for anything that isn't a loop Phi.
        if merged.is_null() {
            rt::dcheck!(Self::is_exception_handler(this) || Self::is_unmerged_loop(this));
            rt::dcheck!((*this).predecessors_so_far == 0);
            // Initialise the alternatives list and cache the alternative
            // representations of the node.
            if !per_predecessor_alternatives.is_null() {
                ThreadedListBase::construct(per_predecessor_alternatives);
                ThreadedListBase::add(
                    per_predecessor_alternatives,
                    Zone::make(
                        Graph::zone(graph),
                        MergePointInterpreterFrameStateAlternatives::new(KnownNodeAspects::try_get_info_for(
                            unmerged_aspects,
                            unmerged,
                        )),
                    ),
                );
                // DCHECK(is_exception_handler());
            }
            return unmerged;
        }
        let update_loop_phi_type = move |result: *mut Phi, unmerged_type: NodeType| {
            rt::dcheck!(Phi::is_loop_phi(result));
            if (*this).predecessors_so_far == 0 {
                // For loop Phis, `type` is always Unknown until the backedge has been
                // bound, so there is no point in updating it here.
                Phi::set_post_loop_type(result, unmerged_type);
                if optimistic_loop_phis {
                    // In the case of optimistic loop headers we try to speculatively use
                    // the type of the incomming argument as the phi type. We verify if that
                    // happened to be true before allowing the loop to conclude in
                    // `try_merge_loop`. Some types which are known to cause issues are
                    // generalized here.
                    let mut initial_optimistic_type = unmerged_type;
                    if !is_empty_node_type(intersect_type(unmerged_type, node_type::STRING)) {
                        // Make sure we don't depend on something being an internalized string
                        // in particular, by making the type cover all String subtypes.
                        initial_optimistic_type = union_type(unmerged_type, node_type::STRING);
                    }
                    Phi::set_type(result, initial_optimistic_type);
                }
            } else {
                if optimistic_loop_phis {
                    let node_info = KnownNodeAspects::try_get_mutable_info_for(
                        (*this).known_node_aspects.arrow(),
                        result as *mut ValueNode,
                    );
                    if !node_info.is_null() {
                        NodeInfo::union_type(node_info, unmerged_type);
                    }
                    Phi::merge_type(result, unmerged_type);
                }
                Phi::merge_post_loop_type(result, unmerged_type);
            }
        };
        let mut result =
            NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*merged).base.base);
        if !result.is_null() && Phi::merge_state_mut(result) == this {
            // It's possible that merged == unmerged at this point since loop-phis are
            // not dropped if they are only assigned to themselves in the loop.
            rt::dcheck!(Phi::owner(result).eq(owner));
            // Don't set inputs on exception phis.
            rt::dcheck!(Phi::is_exception_phi(result) == Self::is_exception_handler(this));
            if Self::is_exception_handler(this) {
                // If an inlined allocation flows to an exception phi, we should consider
                // as an use.
                if NodeBase::is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(&raw const (*unmerged).base.base) {
                    ValueNode::add_use(unmerged);
                }
                return result as *mut ValueNode;
            }
            let unmerged_type = KnownNodeAspects::get_type_unchecked(unmerged_aspects, Graph::broker(graph), unmerged);
            if Phi::is_loop_phi(result) {
                update_loop_phi_type(result, unmerged_type);
            } else {
                Phi::merge_type(result, unmerged_type);
            }
            unmerged = ensure_tagged(
                graph,
                unmerged_aspects,
                unmerged,
                *(*this).predecessors.offset((*this).predecessors_so_far as isize),
            );
            NodeBase::set_input(&raw mut (*result).base.base, (*this).predecessors_so_far as i32, unmerged);
            return result as *mut ValueNode;
        }
        if merged == unmerged {
            // Cache the alternative representations of the unmerged node.
            if !per_predecessor_alternatives.is_null() {
                // DCHECK_EQ(per_predecessor_alternatives->length_for_test(), predecessors_so_far);
                ThreadedListBase::add(
                    per_predecessor_alternatives,
                    Zone::make(
                        Graph::zone(graph),
                        MergePointInterpreterFrameStateAlternatives::new(KnownNodeAspects::try_get_info_for(
                            unmerged_aspects,
                            unmerged,
                        )),
                    ),
                );
                // DCHECK(is_exception_handler());
            }
            return merged;
        }
        // We should always statically know what the context is, so we should never
        // create Phis for it. The exception is resumable functions and OSR, where the
        // context should be statically known but we lose that static information
        // across the resume / OSR entry.
        // DCHECK_IMPLIES(owner == interpreter::Register::current_context() || (is_exception_handler() && owner ==
        //     catch_block_context_register()), graph->MayNeedContextPhis());
        // Up to this point all predecessors had the same value for this interpreter
        // frame slot. Now that we find a distinct value, insert a copy of the first
        // value for each predecessor seen so far, in addition to the new value.
        // TODO(verwaest): Unclear whether we want this for Maglev: Instead of
        // letting the register allocator remove phis, we could always merge through
        // the frame slot. In that case we only need the inputs for representation
        // selection, and hence could remove duplicate inputs. We'd likely need to
        // attach the interpreter register to the phi in that case?

        // For exception phis, just allocate exception handlers.
        if Self::is_exception_handler(this) {
            // ... and add an use if inputs are inlined allocation.
            if NodeBase::is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(&raw const (*merged).base.base) {
                ValueNode::add_use(merged);
            }
            if NodeBase::is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(&raw const (*unmerged).base.base) {
                ValueNode::add_use(unmerged);
            }
            return Self::new_exception_phi(this, Graph::zone(graph), owner);
        }
        result = NodeBase::make_usize_with_2_args::<
            Phi,
            *mut Self,
            *mut Register,
            *mut *mut Self,
            _,
            0,
            { NodeBase::OPCODE_OF_PHI as u16 },
            NodeBase,
        >(Graph::zone(graph), (*this).predecessor_count as usize, &mut { this }, &raw mut owner);
        if V8_FLAGS.trace_maglev_graph_building.to_value() {
            let mut i: u32 = 0;
            while i < (*this).predecessor_count {
                NodeBase::initialize_input_null(&raw mut (*result).base.base, i as i32);
                i += 1;
            }
        }
        let merged_type = ValueNode::get_static_type(merged, Graph::broker(graph));
        let mut type_ = intersect_type(
            merged_type,
            Self::alternative_type(this, ThreadedListBase::first(per_predecessor_alternatives)),
        );
        let is_tagged = ValueNode::is_tagged(merged);
        let mut i: i32 = 0;
        let mut begin = ThreadedListBase::begin_mut(per_predecessor_alternatives);
        let end = ThreadedListBase::end_mut(per_predecessor_alternatives);
        while !begin.eq(end) {
            let alt =
                *ThreadedListBaseIterator::deref(&raw mut begin) as *const MergePointInterpreterFrameStateAlternatives;
            let mut tagged: *mut ValueNode =
                if is_tagged { merged } else { MergePointInterpreterFrameStateAlternatives::tagged_alternative(alt) };
            if tagged.is_null() {
                rt::dcheck!(!alt.is_null());
                tagged = non_tagged_to_tagged(
                    graph,
                    MergePointInterpreterFrameStateAlternatives::node_type(alt),
                    merged,
                    *(*this).predecessors.offset(i as isize),
                );
            }
            NodeBase::set_input(&raw mut (*result).base.base, i, tagged);
            type_ = union_type(type_, intersect_type(merged_type, Self::alternative_type(this, alt)));
            i = i.wrapping_add(1);
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        rt::dcheck!(i as i128 == (*this).predecessors_so_far as i128);
        // Note: it's better to call GetType on {unmerged} before updating it with
        // ensure_tagged, since untagged nodes have a higher chance of having a
        // StaticType.
        let unmerged_type = KnownNodeAspects::get_type_unchecked(unmerged_aspects, Graph::broker(graph), unmerged);
        unmerged = ensure_tagged(
            graph,
            unmerged_aspects,
            unmerged,
            *(*this).predecessors.offset((*this).predecessors_so_far as isize),
        );
        NodeBase::set_input(&raw mut (*result).base.base, (*this).predecessors_so_far as i32, unmerged);
        if Phi::is_loop_phi(result) {
            rt::dcheck!(Phi::is_unmerged_loop_phi(result));
            update_loop_phi_type(result, type_);
        } else {
            Phi::set_type(result, union_type(type_, unmerged_type));
        }
        ThreadedListBase::add(&raw mut (*this).phis, result);
        result as *mut ValueNode
    }

    pub unsafe fn merge_loop_value(
        this: *mut Self,
        graph: *mut Graph,
        is_tracing: bool,
        owner: Register,
        unmerged_aspects: *const KnownNodeAspects,
        merged: *mut ValueNode,
        mut unmerged: *mut ValueNode,
    ) {
        let result = NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*merged).base.base);
        if result.is_null() || Phi::merge_state_mut(result) != this {
            // Not a loop phi, we don't have to do anything.
            return;
        }
        rt::dcheck!(Phi::owner(result).eq(owner));
        let unmerged_type = KnownNodeAspects::get_type_unchecked(unmerged_aspects, Graph::broker(graph), unmerged);
        unmerged = ensure_tagged(
            graph,
            unmerged_aspects,
            unmerged,
            *(*this).predecessors.offset((*this).predecessors_so_far as isize),
        );
        NodeBase::set_input(&raw mut (*result).base.base, (*this).predecessor_count.wrapping_sub(1) as i32, unmerged);
        Phi::merge_post_loop_type(result, unmerged_type);
        // We've just merged the backedge, which means that future uses of this Phi
        // will be after the loop, so we can now promote `post_loop_type` to the
        // regular `type`.
        rt::dcheck!((*this).predecessors_so_far == (*this).predecessor_count.wrapping_sub(1));
        Phi::promote_post_loop_type(result);
        let unmerged_phi =
            NodeBase::try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*unmerged).base.base);
        if !unmerged_phi.is_null() {
            // Propagating the `use_repr` from {result} to {unmerged_phi}.
            Phi::record_use_repr_hint(unmerged_phi, Phi::use_repr_hints(result), false);
        } else {
            let call = NodeBase::try_cast_mut::<
                CallKnownJSFunction,
                { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 },
            >(&raw mut (*unmerged).base.base);
            if !call.is_null() {
                CallKnownJSFunction::record_use_repr_hint(call, Phi::use_repr_hints(result));
            }
        }
    }

    pub unsafe fn new_loop_phi(this: *mut Self, zone: *mut Zone, mut reg: Register) -> *mut ValueNode {
        rt::dcheck!((*this).predecessors_so_far == 0);
        // Create a new loop phi, which for now is empty.
        let result = NodeBase::make_usize_with_2_args::<
            Phi,
            *mut Self,
            *mut Register,
            *mut *mut Self,
            _,
            0,
            { NodeBase::OPCODE_OF_PHI as u16 },
            NodeBase,
        >(zone, (*this).predecessor_count as usize, &mut { this }, &raw mut reg);
        if V8_FLAGS.trace_maglev_graph_building.to_value() {
            let mut i: u32 = 0;
            while i < (*this).predecessor_count {
                NodeBase::initialize_input_null(&raw mut (*result).base.base, i as i32);
                i += 1;
            }
        }
        ThreadedListBase::add(&raw mut (*this).phis, result);
        result as *mut ValueNode
    }

    pub unsafe fn reduce_phi_predecessor_count(this: *mut Self, num: u32) {
        let mut begin = ThreadedListBase::begin_mut(&raw mut (*this).phis);
        let end = ThreadedListBase::end_mut(&raw mut (*this).phis);
        while !begin.eq(end) {
            let phi = *ThreadedListBaseIterator::deref(&raw mut begin);
            NodeBase::reduce_input_count(&raw mut (*phi).base.base, num as i32);
            if (*this).predecessors_so_far == (*this).predecessor_count.wrapping_sub(1)
                && (*this).predecessor_count > 1
                && Phi::is_loop_phi(phi)
            {
                Phi::promote_post_loop_type(phi);
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn is_unreachable_by_forward_edge(this: *const Self) -> bool {
        rt::dcheck!((*this).predecessors_so_far == (*this).predecessor_count);
        // DCHECK_IMPLIES(is_loop(), predecessor_at(predecessor_count - 1)->control_node()->Is<JumpLoop>());
        match (*this).predecessor_count {
            0 => {
                // This happens after the back-edge of a resumable loop died at which
                // point we mark it non-looping.
                rt::dcheck!(!Self::is_loop(this));
                true
            }
            1 => Self::is_loop(this),
            _ => false,
        }
    }

    pub unsafe fn is_unreachable(this: *const Self) -> bool {
        if Self::is_exception_handler(this) {
            return false;
        }
        if Self::is_resumable_loop(this) {
            return false;
        }
        Self::is_unreachable_by_forward_edge(this)
    }

    pub unsafe fn remove_predecessor_at(this: *mut Self, predecessor_id: i32) {
        // Only call this function if we have already process all merge points.
        rt::dcheck!((*this).predecessors_so_far == (*this).predecessor_count);
        rt::dcheck!((*this).predecessor_count > 0);
        // Shift predecessors by 1.
        let mut i = predecessor_id as u32;
        while i < (*this).predecessor_count.wrapping_sub(1) {
            *(*this).predecessors.offset(i as isize) = *(*this).predecessors.offset((i + 1) as isize);
            // Update cache in unconditional control node.
            let control = BasicBlock::control_node(*(*this).predecessors.offset(i as isize));
            let unconditional_control = NodeBase::try_cast_mut_unconditional_control_node(control as *mut NodeBase);
            if !unconditional_control.is_null() {
                rt::dcheck!(UnconditionalControlNode::predecessor_id(unconditional_control) as i128 == (i + 1) as i128);
                UnconditionalControlNode::set_predecessor_id(unconditional_control, i as i32);
            }
            i += 1;
        }
        // Remove Phi input of index predecessor_id.
        let range = Self::phis(this);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let phi = *ThreadedListBaseIterator::deref(&raw mut begin);
            rt::dcheck!(
                NodeBase::input_count(&raw const (*phi).base.base) as i128 == (*this).predecessor_count as i128
            );
            if !NodeBase::input_mut(&raw mut (*phi).base.base, predecessor_id).node().is_null() {
                Input::clear(&mut NodeBase::input_mut(&raw mut (*phi).base.base, predecessor_id));
            }
            // Shift phi inputs by 1.
            let mut i = predecessor_id;
            while i < NodeBase::input_count(&raw const (*phi).base.base).wrapping_sub(1) {
                // Do not call change_input, since we don't want to update the use count.
                NodeBase::move_input(&raw mut (*phi).base.base, i, i + 1);
                i += 1;
            }
            NodeBase::reduce_input_count(&raw mut (*phi).base.base, 1);
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        (*this).predecessor_count = (*this).predecessor_count.wrapping_sub(1);
        (*this).predecessors_so_far = (*this).predecessors_so_far.wrapping_sub(1);
    }

    pub unsafe fn print_virtual_objects(
        this: *mut Self,
        info: *const MaglevCompilationInfo,
        from_ifs: VirtualObjectList,
    ) {
        if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    *t.p() = Tracer::new(info);
                    t.live()
                });
                TraceLogger::shl_trace_virtual_objects(
                    TraceLogger::shl_i8(
                        TraceLogger::shl_2(t_2.live(), TraceColor::INFO),
                        rt::literal(b"  - VOs (IFS): \0"),
                    ),
                    &{
                        let mut v = rt::room!(TraceVirtualObjects);
                        v.virtual_objects = &raw const from_ifs;
                        v
                    },
                );
            }
        }
        if (*this).known_node_aspects.to_bool() {
            if V8_FLAGS.trace_maglev_graph_building.to_value() && MaglevCompilationInfo::is_tracing_enabled(info) {
                {
                    rt::temp!(t, Tracer);
                    rt::temp!(t_2, TraceLogger);
                    TraceLogger::construct(t_2.p(), {
                        *t.p() = Tracer::new(info);
                        t.live()
                    });
                    TraceLogger::shl_trace_virtual_objects(
                        TraceLogger::shl_i8(
                            TraceLogger::shl_2(t_2.live(), TraceColor::INFO),
                            rt::literal(b"  - VOs (merge): \0"),
                        ),
                        &{
                            let mut v = rt::room!(TraceVirtualObjects);
                            v.virtual_objects =
                                KnownNodeAspects::virtual_objects_mut((*this).known_node_aspects.arrow());
                            v
                        },
                    );
                }
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/maglev/maglev_interpreter_frame_state.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
