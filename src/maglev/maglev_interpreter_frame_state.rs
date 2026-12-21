// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-interpreter-frame-state.cc, src/maglev/maglev-interpreter-frame-state.h

use crate::imports::cout;
use crate::include::v8_internal::SMI_MAX_VALUE;
use crate::lib::algorithm::any_of_3;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{eq_unique_ptr, unique_ptr};
use crate::lib::optional::NULLOPT;
use crate::lib::ostream::print_str;
use crate::lib::string::string;
use crate::lib::tuple::{get_value_node, tuple_3};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::{check_lt, unreachable};
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::threaded_list::ThreadedListBase;
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::print_object_ref;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{PrintNode, PrintNodeLabel};
use crate::src::maglev::maglev_graph_printer::ProcessClosure;
use crate::src::maglev::maglev_ir::{
    CallKnownJSFunction, DeoptFrame, Float64ToTagged, HoleyFloat64ToTagged, InlinedAllocation, Int32Constant,
    Int32ToNumber, IntPtrToNumber, NodeBase, NumberConversionMode, Phi, PropertyKey, Uint32ToNumber, UnsafeSmiTagInt32,
    UnsafeSmiTagUint32, ValueNode, ValueRepresentation, VirtualObjectList,
};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspectsDeleter, NodeInfo};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, intersect_type, is_empty_node_type, node_type, node_type_is, node_type_is_smi,
    union_type,
};
use crate::src::maglev::maglev_regalloc_data::{ALLOCATABLE_DOUBLE_REGISTER_COUNT, ALLOCATABLE_GENERAL_REGISTER_COUNT};
use crate::src::maglev::maglev_register_frame_array::RegisterFrameArray;
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger, TraceVirtualObjects, Tracer};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneSet;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterFrameState {
    pub frame: RegisterFrameArray<Ptr<ValueNode>>,
    pub known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
}

impl InterpreterFrameState {
    #[inline]
    pub unsafe fn destroy(&self) { self.known_node_aspects.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(
        info: Ptr<MaglevCompilationUnit>,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) -> Self {
        let _known_node_aspects = rt::guard(known_node_aspects.p());
        let this = Self {
            frame: RegisterFrameArray::<Ptr<ValueNode>>::new(info),
            known_node_aspects: unique_ptr::new_move(known_node_aspects.p()),
        };
        *this.frame.index_mut(Register::virtual_accumulator()).m() = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn set_accumulator(&self, value: Ptr<ValueNode>) {
        // Conversions should be stored in known_node_aspects/NodeInfo.
        *self.frame.index_mut(Register::virtual_accumulator()).m() = value.unwrap();
    }

    #[inline]
    // DCHECK_NOT_NULL(frame[interpreter::Register::virtual_accumulator()]);
    // DCHECK(!frame[interpreter::Register::virtual_accumulator()]->is_conversion());
    pub unsafe fn accumulator(self) -> Ptr<ValueNode> { *self.frame.index(Register::virtual_accumulator()) }

    #[inline]
    pub unsafe fn set(&self, reg: Register, value: Ptr<ValueNode>) {
        rt::dcheck!(
            !reg.is_parameter()
                || (reg.eq(Register::current_context())
                    || reg.eq(Register::function_closure())
                    || reg.eq(Register::virtual_accumulator())
                    || reg.to_parameter_index() >= 0)
        );
        // Conversions should be stored in known_node_aspects/NodeInfo.
        *self.frame.index_mut(reg).m() = value.unwrap();
    }

    #[inline]
    // DCHECK_IMPLIES(reg.is_parameter(), reg == interpreter::Register::current_context() || reg ==
    //     interpreter::Register::function_closure() || reg == interpreter::Register::virtual_accumulator() ||
    //     reg.to_parameter_index() >= 0);
    // DCHECK_NOT_NULL(frame[reg]);
    // DCHECK(!frame[reg]->is_conversion());
    pub unsafe fn get(self, reg: Register) -> Ptr<ValueNode> { *self.frame.index(reg) }

    #[inline]
    pub unsafe fn known_node_aspects_mut(&self) -> Ptr<KnownNodeAspects> { self.known_node_aspects.get() }

    #[inline]
    pub unsafe fn known_node_aspects(self) -> Ptr<KnownNodeAspects> { self.known_node_aspects.get() }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        &self,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(known_node_aspects.p());
        // DCHECK_NOT_NULL(known_node_aspects);
        self.known_node_aspects.assign_move::<(), (), ()>(known_node_aspects.p());
    }

    #[inline]
    pub unsafe fn take_known_node_aspects(&self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        unique_ptr::new_move(self.known_node_aspects.p())
    }

    #[inline]
    // DCHECK_NOT_NULL(known_node_aspects);
    pub unsafe fn virtual_objects(self) -> Ptr<VirtualObjectList> { self.known_node_aspects.virtual_objects_mut() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactInterpreterFrameState {
    pub live_registers_and_accumulator: Ptr<Ptr<ValueNode>>,
    pub liveness: Ptr<BytecodeLivenessState>,
}

impl CompactInterpreterFrameState {
    #[inline]
    pub unsafe fn new(info: Ptr<MaglevCompilationUnit>, liveness: Ptr<BytecodeLivenessState>) -> Self {
        Self {
            live_registers_and_accumulator: info
                .zone()
                .allocate_array::<Ptr<ValueNode>>(Self::size_for(info, liveness)),
            liveness,
        }
    }

    #[inline]
    pub unsafe fn with_state(
        info: Ptr<MaglevCompilationUnit>,
        liveness: Ptr<BytecodeLivenessState>,
        state: Ptr<InterpreterFrameState>,
    ) -> Self {
        let this = Self::new(info, liveness);
        this.for_each_value_mut(info, move |entry: Ptr<Ptr<ValueNode>>, reg: Register| {
            *entry.m() = state.get(reg);
        });
        this
    }

    #[inline]
    pub unsafe fn for_each_parameter(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < info.parameter_count() as i32 {
            let reg = Register::from_parameter_index(i);
            f(*self.live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_parameter_closure(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < info.parameter_count() as i32 {
            let reg = Register::from_parameter_index(i);
            f(self.live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_parameter_mut(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < info.parameter_count() as i32 {
            let reg = Register::from_parameter_index(i);
            f(self.live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_parameter_mut_closure(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        let mut i: i32 = 0;
        while i < info.parameter_count() as i32 {
            let reg = Register::from_parameter_index(i);
            f(*self.live_registers_and_accumulator.offset(i as isize), reg);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn for_each_local(&self, info: Ptr<MaglevCompilationUnit>, f: impl Fn(Ptr<ValueNode>, Register) + Copy) {
        let mut live_reg: i32 = 0;
        let begin = self.liveness.begin();
        let end = self.liveness.end();
        while begin.ne(end.p()) {
            let register_index = begin.deref();
            let reg = Register::new(register_index);
            f(
                *self.live_registers_and_accumulator.offset(
                    (info.parameter_count() as i32 + Self::CONTEXT_REGISTER_COUNT).wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_local_closure(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let begin = self.liveness.begin();
        let end = self.liveness.end();
        while begin.ne(end.p()) {
            let register_index = begin.deref();
            let reg = Register::new(register_index);
            f(
                self.live_registers_and_accumulator.offset(
                    (info.parameter_count() as i32 + Self::CONTEXT_REGISTER_COUNT).wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_local_mut(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let begin = self.liveness.begin();
        let end = self.liveness.end();
        while begin.ne(end.p()) {
            let register_index = begin.deref();
            let reg = Register::new(register_index);
            f(
                self.live_registers_and_accumulator.offset(
                    (info.parameter_count() as i32 + Self::CONTEXT_REGISTER_COUNT).wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_local_mut_closure(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        let mut live_reg: i32 = 0;
        let begin = self.liveness.begin();
        let end = self.liveness.end();
        while begin.ne(end.p()) {
            let register_index = begin.deref();
            let reg = Register::new(register_index);
            f(
                *self.live_registers_and_accumulator.offset(
                    (info.parameter_count() as i32 + Self::CONTEXT_REGISTER_COUNT).wrapping_add(live_reg) as isize,
                ),
                reg,
            );
            live_reg = live_reg.wrapping_add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_register(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        self.for_each_parameter_mut(info, f);
        f(self.context_mut(info), Register::current_context());
        self.for_each_local_mut(info, f);
    }

    #[inline]
    pub unsafe fn for_each_register_closure(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        self.for_each_parameter_mut_closure(info, f);
        f(*self.context_mut(info), Register::current_context());
        self.for_each_local_mut_closure(info, f);
    }

    #[inline]
    pub unsafe fn for_each_register_closure_2(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        self.for_each_parameter(info, f);
        f(*self.context(info), Register::current_context());
        self.for_each_local(info, f);
    }

    #[inline]
    pub unsafe fn for_each_register_closure_3(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        self.for_each_parameter_closure(info, f);
        f(self.context(info), Register::current_context());
        self.for_each_local_closure(info, f);
    }

    #[inline]
    pub unsafe fn for_each_value_mut(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        self.for_each_register(info, f);
        if self.liveness.accumulator_is_live() {
            f(self.accumulator_mut(info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn for_each_value_mut_2(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        self.for_each_register_closure(info, f);
        if self.liveness.accumulator_is_live() {
            f(*self.accumulator_mut(info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn for_each_value_3(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<ValueNode>, Register) + Copy,
    ) {
        self.for_each_register_closure_2(info, f);
        if self.liveness.accumulator_is_live() {
            let p = self.accumulator(info);
            let a = Register::virtual_accumulator();
            f(*p, a);
        }
    }

    #[inline]
    pub unsafe fn for_each_value_2(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        f: impl Fn(Ptr<Ptr<ValueNode>>, Register) + Copy,
    ) {
        self.for_each_register_closure_3(info, f);
        if self.liveness.accumulator_is_live() {
            f(self.accumulator(info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn for_each_value(&self, info: Ptr<MaglevCompilationUnit>, f: impl Fn(Ptr<ValueNode>, Register) + Copy) {
        self.for_each_register_closure_2(info, f);
        if self.liveness.accumulator_is_live() {
            f(*self.accumulator(info), Register::virtual_accumulator());
        }
    }

    #[inline]
    pub unsafe fn liveness(&self) -> Ptr<BytecodeLivenessState> { self.liveness }

    #[inline]
    // DCHECK(liveness->accumulator_is_live());
    pub unsafe fn accumulator_mut(&self, info: Ptr<MaglevCompilationUnit>) -> Ptr<Ptr<ValueNode>> {
        self.live_registers_and_accumulator.add(self.size(info).wrapping_sub(1))
    }

    #[inline]
    // DCHECK(liveness->accumulator_is_live());
    pub unsafe fn accumulator(&self, info: Ptr<MaglevCompilationUnit>) -> Ptr<Ptr<ValueNode>> {
        self.live_registers_and_accumulator.add(self.size(info).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn context_mut(&self, info: Ptr<MaglevCompilationUnit>) -> Ptr<Ptr<ValueNode>> {
        self.live_registers_and_accumulator.offset(info.parameter_count() as isize)
    }

    #[inline]
    pub unsafe fn context(&self, info: Ptr<MaglevCompilationUnit>) -> Ptr<Ptr<ValueNode>> {
        self.live_registers_and_accumulator.offset(info.parameter_count() as isize)
    }

    #[inline]
    pub unsafe fn get_value_of(&self, reg: Register, info: Ptr<MaglevCompilationUnit>) -> Ptr<ValueNode> {
        rt::dcheck!(reg.is_valid());
        if reg.eq(Register::current_context()) {
            return *self.context(info);
        }
        if reg.eq(Register::virtual_accumulator()) {
            return *self.accumulator(info);
        }
        if reg.is_parameter() {
            rt::dcheck!(reg.to_parameter_index() < info.parameter_count() as i32);
            return *self.live_registers_and_accumulator.offset(reg.to_parameter_index() as isize);
        }
        let mut live_reg: i32 = 0;
        // TODO(victorgomes): See if we can do better than a linear search here.
        let begin = self.liveness.begin();
        let end = self.liveness.end();
        while begin.ne(end.p()) {
            let register_index = begin.deref();
            if reg.eq(Register::new(register_index)) {
                return *self.live_registers_and_accumulator.offset(
                    (info.parameter_count() as i32 + Self::CONTEXT_REGISTER_COUNT).wrapping_add(live_reg) as isize,
                );
            }
            live_reg = live_reg.wrapping_add(1);
            begin.inc();
        }
        // No value in this frame state.
        Ptr::null()
    }

    #[inline]
    pub unsafe fn size(&self, info: Ptr<MaglevCompilationUnit>) -> usize { Self::size_for(info, self.liveness) }

    #[inline]
    pub unsafe fn size_for(info: Ptr<MaglevCompilationUnit>, liveness: Ptr<BytecodeLivenessState>) -> usize {
        (info.parameter_count() as i32 + Self::CONTEXT_REGISTER_COUNT).wrapping_add(liveness.live_value_count())
            as usize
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
    pub unsafe fn construct(&self) {
        self.m().values = [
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
        self.m().double_values = [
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

    #[inline]
    pub unsafe fn for_each_general_register_closure(&self, f: impl Fn(register_x64::Register, RegisterState) + Copy) {
        let mut current_value = self.values[0].p();
        let range = MaglevAssembler::get_allocatable_registers();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f(reg, *current_value);
            current_value = current_value.add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_general_register(&self, f: impl Fn(register_x64::Register, Ptr<RegisterState>) + Copy) {
        let mut current_value = self.values[0].p();
        let range = MaglevAssembler::get_allocatable_registers();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f(reg, current_value);
            current_value = current_value.add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_double_register_closure(&self, f: impl Fn(XMMRegister, RegisterState) + Copy) {
        let mut current_value = self.double_values[0].p();
        let range = MaglevAssembler::get_allocatable_double_registers();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f(reg, *current_value);
            current_value = current_value.add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_double_register(&self, f: impl Fn(XMMRegister, Ptr<RegisterState>) + Copy) {
        let mut current_value = self.double_values[0].p();
        let range = MaglevAssembler::get_allocatable_double_registers();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f(reg, current_value);
            current_value = current_value.add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_general_register_process_closure(&self, f: Ptr<ProcessClosure>) {
        let mut current_value = self.values[0].p();
        let range = MaglevAssembler::get_allocatable_registers();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f.call(reg, *current_value);
            current_value = current_value.add(1);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_double_register_process_closure(&self, f: Ptr<ProcessClosure>) {
        let mut current_value = self.double_values[0].p();
        let range = MaglevAssembler::get_allocatable_double_registers();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f.call(reg, *current_value);
            current_value = current_value.add(1);
            begin.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergePointInterpreterFrameState {
    pub unit: Ptr<MaglevCompilationUnit>,
    pub predecessor_count: u32,
    pub predecessors_so_far: u32,
    pub bitfield: u32,
    pub merge_offset: i32,
    pub predecessors: Ptr<Ptr<BasicBlock>>,
    pub phis: ThreadedListBase<Phi>,
    pub frame_state: CompactInterpreterFrameState,
    pub known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    pub context_scope_info: ContextScopeInfo,
    /// {pre_predecessor_alternatives} is used to keep track of the alternatives
    /// of Phi inputs. Once the block has been merged, it's not used anymore.
    pub per_predecessor_alternatives: Ptr<ThreadedListBase<MergePointInterpreterFrameStateAlternatives>>,
    /// Set by the register allocator, which only publishes it here once it is
    /// fully initialized. Never set when the Maglev graph is only used as
    /// Turbolev's frontend.
    pub register_state: Ptr<MergePointRegisterState>,
}

impl MergePointInterpreterFrameState {
    /// For catch blocks, store the interpreter register holding the context.
    /// This will be the same value for all incoming merges.
    #[inline(always)]
    pub unsafe fn catch_block_context_register_value(&self) -> Ptr<Register> {
        Ptr::new(&raw const self.per_predecessor_alternatives as *mut Register)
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
    pub tagged_alternative: Ptr<ValueNode>,
    pub next: Ptr<MergePointInterpreterFrameStateAlternatives>,
}

impl MergePointInterpreterFrameStateAlternatives {
    #[inline]
    pub unsafe fn new(node_info: Ptr<NodeInfo>) -> Self {
        Self {
            node_type: if !node_info.is_null() { node_info.type_() } else { node_type::UNKNOWN },
            tagged_alternative: if !node_info.is_null() { node_info.alternative().tagged() } else { Ptr::null() },
            next: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn node_type(&self) -> NodeType { self.node_type }

    #[inline]
    pub unsafe fn tagged_alternative(&self) -> Ptr<ValueNode> { self.tagged_alternative }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }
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
    pub unsafe fn context_scope_info(&self) -> ContextScopeInfo { self.context_scope_info }

    #[inline]
    pub unsafe fn has_context_scope_info(&self) -> bool { self.context_scope_info.has_value() }

    /// Merges a dead framestate (e.g. one which has been early terminated with a
    /// deopt).
    #[inline]
    pub unsafe fn merge_dead(&self, compilation_unit: Ptr<MaglevCompilationUnit>, num: u32) {
        rt::dcheck!(self.predecessor_count >= num);
        rt::dcheck!(self.predecessors_so_far < self.predecessor_count);
        self.reduce_phi_predecessor_count(num);
        self.m().predecessor_count = self.predecessor_count.wrapping_sub(num);
        rt::dcheck!(self.predecessors_so_far <= self.predecessor_count);
    }

    /// Merges a dead loop framestate (e.g. one where the block containing the
    /// JumpLoop has been early terminated with a deopt).
    #[inline]
    pub unsafe fn merge_dead_loop(&self, compilation_unit: Ptr<MaglevCompilationUnit>) {
        // This should be the last predecessor we try to merge.
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count.wrapping_sub(1));
        rt::dcheck!(self.is_unmerged_loop());
        self.merge_dead(compilation_unit, 1);
        // This means that this is no longer a loop.
        self.clear_is_loop();
    }

    /// Clears dead loop state, after all merges have already be done.
    #[inline]
    pub unsafe fn turn_loop_into_regular_block(&self) {
        rt::dcheck!(self.is_loop());
        self.m().predecessor_count = self.predecessor_count.wrapping_sub(1);
        self.m().predecessors_so_far = self.predecessors_so_far.wrapping_sub(1);
        self.reduce_phi_predecessor_count(1);
        self.clear_is_loop();
    }

    /// Returns and clears the known node aspects on this state. Expects to only
    /// ever be called once, when starting a basic block with this state.
    #[inline]
    // DCHECK_NOT_NULL(known_node_aspects);
    pub unsafe fn take_known_node_aspects(&self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        unique_ptr::new_move(self.known_node_aspects.p())
    }

    #[inline]
    pub unsafe fn clone_known_node_aspects(&self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        (*self.known_node_aspects.arrow()).clone()
    }

    #[inline]
    pub unsafe fn clear_known_node_aspects(&self) { self.known_node_aspects.reset(Ptr::null()); }

    #[inline]
    pub unsafe fn merge_node_aspects(&self, zone: Ptr<Zone>, known_node_aspects: Ptr<KnownNodeAspects>) {
        if !self.known_node_aspects.to_bool() {
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped((*known_node_aspects).clone()).0));
        } else {
            self.known_node_aspects.merge(known_node_aspects, zone);
        }
    }

    #[inline]
    pub unsafe fn merge_node_aspects_unique_ptr(
        &self,
        zone: Ptr<Zone>,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(known_node_aspects.p());
        // DCHECK_NOT_NULL(known_node_aspects);
        if !self.known_node_aspects.to_bool() {
            self.known_node_aspects.assign_move::<(), (), ()>(known_node_aspects.p());
        } else {
            // DCHECK_NE(known_node_aspects.get(), known_node_aspects.get());
            self.known_node_aspects.merge(known_node_aspects.deref(), zone);
        }
    }

    #[inline]
    pub unsafe fn frame_state(&self) -> Ptr<CompactInterpreterFrameState> { self.frame_state.p() }

    #[inline]
    pub unsafe fn has_register_state(&self) -> bool { !self.register_state.is_null() }

    #[inline]
    // DCHECK_NOT_NULL(register_state);
    pub unsafe fn register_state(&self) -> Ptr<MergePointRegisterState> { self.register_state }

    #[inline]
    pub unsafe fn set_register_state(&self, register_state: Ptr<MergePointRegisterState>) {
        rt::dcheck!(self.register_state.is_null());
        rt::dcheck!(!register_state.is_null());
        self.m().register_state = register_state;
    }

    #[inline]
    pub unsafe fn has_phi(&self) -> bool { !self.phis.is_empty() }

    #[inline]
    pub unsafe fn phis(&self) -> Ptr<ThreadedListBase<Phi>> { self.phis.p() }

    /// Takes ownership of the phis of {from}, reparenting them to this merge
    /// state so that Phi::merge_state() stays consistent with the block they now
    /// belong to. {from}'s phi list is left empty.
    #[inline]
    pub unsafe fn take_phis_from(&self, from: Ptr<Self>) {
        let range = from.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            phi.m().merge_state = self.p();
            begin.inc();
        }
        self.phis.append(from.phis());
    }

    #[inline]
    pub unsafe fn predecessor_count(&self) -> u32 { self.predecessor_count }

    #[inline]
    pub unsafe fn predecessors_so_far(&self) -> u32 { self.predecessors_so_far }

    #[inline]
    // DCHECK_LE(predecessors_so_far, predecessor_count);
    // DCHECK_LT(i, predecessors_so_far);
    pub unsafe fn predecessor_at(&self, i: i32) -> Ptr<BasicBlock> { *self.predecessors.offset(i as isize) }

    #[inline]
    pub unsafe fn set_predecessor_at(&self, i: i32, val: Ptr<BasicBlock>) {
        rt::dcheck!(self.predecessors_so_far <= self.predecessor_count);
        rt::dcheck!((i as i128) < self.predecessors_so_far as i128);
        *self.predecessors.offset(i as isize).m() = val;
    }

    #[inline]
    pub unsafe fn is_loop(&self) -> bool { matches!(self.basic_block_type(), BasicBlockType::LoopHeader) }

    #[inline]
    // DCHECK(is_exception_handler());
    pub unsafe fn exception_handler_was_used(&self) -> bool {
        matches!(self.basic_block_type(), BasicBlockType::ExceptionHandlerStart)
    }

    #[inline]
    pub unsafe fn is_exception_handler(&self) -> bool {
        matches!(self.basic_block_type(), BasicBlockType::ExceptionHandlerStart)
            || matches!(self.basic_block_type(), BasicBlockType::UnusedExceptionHandlerStart)
    }

    #[inline]
    pub unsafe fn is_unmerged_loop(&self) -> bool {
        // If this is a loop and not all predecessors are set, then the loop isn't
        // merged yet.
        rt::dcheck!(!self.is_loop() || self.predecessor_count > 0);
        self.is_loop() && self.predecessors_so_far < self.predecessor_count
    }

    #[inline]
    pub unsafe fn basic_block_type(&self) -> BasicBlockType { <BitField<BasicBlockType, 0, 2>>::decode(self.bitfield) }

    #[inline]
    pub unsafe fn is_resumable_loop(&self) -> bool {
        let res = <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.bitfield);
        rt::dcheck!(!res || self.is_loop());
        res
    }

    #[inline]
    pub unsafe fn is_loop_with_peeled_iteration(&self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.bitfield)
    }

    #[inline]
    pub unsafe fn set_is_loop_with_peeled_iteration(&self) {
        rt::dcheck!(self.is_loop());
        rt::dcheck!(!self.is_resumable_loop());
        self.m().bitfield = <BitField<bool, 3, 1>>::update::<
            { <BitField<bool, 3, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_3 },
        >(self.bitfield, true);
    }

    #[inline]
    pub unsafe fn merge_offset(&self) -> i32 { self.merge_offset }

    #[inline]
    pub unsafe fn unit(&self) -> Ptr<MaglevCompilationUnit> { self.unit }

    #[inline]
    // DCHECK(is_exception_handler());
    pub unsafe fn catch_block_context_register(&self) -> Register { *self.catch_block_context_register_value() }

    #[inline]
    pub unsafe fn new_exception_phi(&self, zone: Ptr<Zone>, mut reg: Register) -> Ptr<ValueNode> {
        rt::dcheck!(self.predecessor_count == 0);
        rt::dcheck!(self.predecessors.is_null());
        let result = NodeBase::make_usize_with_2_args::<Phi, Ptr<Self>, Ptr<Register>, Ptr<Self>, _, 0, 0>(
            zone,
            0,
            Ptr::to(&mut { self.p() }),
            reg.p(),
        );
        self.phis.add(result);
        result.cast()
    }
}

/// Merge states of loop headers carry additional fields. They are only created
/// by new_for_loop; is_loop() implies that the state is a
/// LoopMergePointInterpreterFrameState.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopMergePointInterpreterFrameState {
    pub base: MergePointInterpreterFrameState,
    pub loop_effects: Ptr<LoopEffects>,
    /// The KNA from the backedge (end of the loop).
    pub backedge_known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    pub loop_header_effect_epoch: u32,
    /// The deopt frame for the backedge, in case we want to insert a deopting
    /// conversion during phi untagging. It is set when visiting the JumpLoop.
    pub backedge_deopt_frame: Ptr<DeoptFrame>,
    pub speculation_feedback: FeedbackSource,
}

rt::derives!(LoopMergePointInterpreterFrameState, base: MergePointInterpreterFrameState);

impl LoopMergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn set_loop_effects(&self, loop_effects: Ptr<LoopEffects>) { self.m().loop_effects = loop_effects; }

    #[inline]
    pub unsafe fn loop_effects(&self) -> Ptr<LoopEffects> { self.loop_effects }

    #[inline]
    pub unsafe fn initialize_loop_effect_epoch(&self, aspects: Ptr<KnownNodeAspects>) {
        self.m().loop_header_effect_epoch = aspects.effect_epoch;
    }

    /// The feedback slot of the JumpLoop. It remembers whether a speculation that
    /// was made for this loop as a whole has failed.
    #[inline]
    pub unsafe fn set_speculation_feedback(&self, feedback: Ptr<FeedbackSource>) {
        self.m().speculation_feedback = *feedback;
    }

    #[inline]
    pub unsafe fn speculation_feedback(&self) -> Ptr<FeedbackSource> { self.speculation_feedback.p() }

    #[inline]
    // DCHECK_NOT_NULL(backedge_known_node_aspects);
    pub unsafe fn backedge_known_node_aspects(&self) -> Ptr<KnownNodeAspects> { self.backedge_known_node_aspects.get() }

    #[inline]
    pub unsafe fn clear_backedge_known_node_aspects(&self) { self.backedge_known_node_aspects.reset(Ptr::null()); }

    #[inline]
    pub unsafe fn construct(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: Ptr<Ptr<BasicBlock>>,
        liveness: Ptr<BytecodeLivenessState>,
    ) {
        MergePointInterpreterFrameState::construct(
            self,
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            BasicBlockType::LoopHeader,
            liveness,
            ContextScopeInfo::from_nullopt_t(NULLOPT),
        );
        self.m().loop_effects = Ptr::null();
        self.m().backedge_known_node_aspects =
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::from_ptrrtcvoid(Ptr::null());
        self.m().loop_header_effect_epoch = KnownNodeAspects::EFFECT_EPOCH_OVERFLOW;
        self.m().backedge_deopt_frame = Ptr::null();
        self.m().speculation_feedback = FeedbackSource::new();
    }
}

impl MergePointInterpreterFrameState {
    #[inline]
    // DCHECK(is_loop());
    pub unsafe fn as_loop_header(&self) -> Ptr<LoopMergePointInterpreterFrameState> { self.p().cast() }

    #[inline]
    pub unsafe fn clear_is_loop(&self) {
        if self.is_loop() {
            self.as_loop_header().clear_backedge_known_node_aspects();
            self.clear_known_node_aspects();
        }
        self.m().bitfield = <BitField<BasicBlockType, 0, 2>>::update::<
            { <BitField<BasicBlockType, 0, 2>>::MASK_BASIC_BLOCK_TYPE },
            0,
            0,
        >(self.bitfield, BasicBlockType::Default);
        self.m().bitfield = <BitField<bool, 2, 1>>::update::<
            { <BitField<bool, 2, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_2 },
        >(self.bitfield, false);
    }
}

// These asserts only exist to avoid accidentally bloating the merge states;
// the sizes can be increased if more fields are actually needed.
const _: () = assert!(size_of::<MergePointInterpreterFrameState>() == 104);

const _: () = assert!(size_of::<LoopMergePointInterpreterFrameState>() == 152);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopEffects {
    pub context_slot_written: ZoneSet<tuple_3<Ptr<ValueNode>>>,
    pub objects_written: ZoneSet<Ptr<ValueNode>>,
    pub keys_cleared: ZoneSet<PropertyKey>,
    pub allocations: ZoneSet<Ptr<InlinedAllocation>>,
    pub unstable_aspects_cleared: bool,
    pub elements_kind_transitioned: bool,
    pub may_have_aliasing_contexts: bool,
    /// The graph builder records the effects of a loop while it builds it, when
    /// calls in the loop aren't inlined yet. RecomputeKnownNodeAspectsProcessor
    /// then recomputes them from the finished graph, which gives more precise
    /// effects, and also the following ones.
    pub is_recomputed: bool,
    /// Whether the loop has any write at all.
    pub has_writes: bool,
    /// Only maps have changed, not the contents of objects.
    pub maps_transitioned: bool,
    pub tagged_elements_written: bool,
}

impl LoopEffects {
    #[inline]
    pub unsafe fn construct(&self, loop_header: i32, zone: Ptr<Zone>) {
        self.context_slot_written.construct(zone);
        self.objects_written.construct(zone);
        self.keys_cleared.construct(zone);
        self.allocations.construct(zone);
        self.m().unstable_aspects_cleared = false;
        self.m().elements_kind_transitioned = false;
        self.m().may_have_aliasing_contexts = false;
        self.m().is_recomputed = false;
        self.m().has_writes = false;
        self.m().maps_transitioned = false;
        self.m().tagged_elements_written = false;
    }

    #[inline]
    pub unsafe fn maps_may_change(&self) -> bool {
        self.unstable_aspects_cleared || self.elements_kind_transitioned || self.maps_transitioned
    }

    #[inline]
    pub unsafe fn writes_context_slot_offset(&self, offset: i32) -> bool {
        any_of_3(
            self.context_slot_written.begin(),
            self.context_slot_written.end(),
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
    pub unsafe fn call(&self, key: Ptr<tuple_3<Ptr<ValueNode>>>) -> bool {
        *get_value_node::<i32, _>(key) == self.offset
    }
}

impl LoopEffects {
    #[inline]
    pub unsafe fn merge(&self, other: Ptr<Self>) {
        if !self.unstable_aspects_cleared {
            self.m().unstable_aspects_cleared = other.unstable_aspects_cleared;
        }
        if !self.elements_kind_transitioned {
            self.m().elements_kind_transitioned = other.elements_kind_transitioned;
        }
        if !self.may_have_aliasing_contexts {
            self.m().may_have_aliasing_contexts = other.may_have_aliasing_contexts;
        }
        self.context_slot_written
            .insert_copy_with_last_value_node(other.context_slot_written.begin(), other.context_slot_written.end());
        self.objects_written.insert_copy_with_last(other.objects_written.begin(), other.objects_written.end());
        self.keys_cleared.insert_copy_with_last(other.keys_cleared.begin(), other.keys_cleared.end());
        self.allocations.insert_copy_with_last(other.allocations.begin(), other.allocations.end());
    }
}

impl LoopMergePointInterpreterFrameState {
    #[inline]
    pub unsafe fn loop_has_effects(&self) -> bool {
        if !self.loop_effects.is_null() && self.loop_effects.is_recomputed {
            return self.loop_effects.has_writes;
        }
        self.loop_header_effect_epoch == KnownNodeAspects::EFFECT_EPOCH_OVERFLOW
            || self.loop_header_effect_epoch != self.backedge_known_node_aspects().effect_epoch
    }
}

impl InterpreterFrameState {
    pub unsafe fn copy_from(
        &self,
        unit: Ptr<MaglevCompilationUnit>,
        state: Ptr<MergePointInterpreterFrameState>,
        preserve_known_node_aspects: bool,
    ) {
        let info = unit.info();
        if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(info)));
            t.shl_2(TraceColor::INFO)
                .shl_i8::<33>(Ptr::new(rt::literal(b"Copying frame state from merge @\0")))
                .shl_ptr(state);
        }
        if self.known_node_aspects.to_bool() {
            state.print_virtual_objects(info, *self.virtual_objects());
        }
        // Eagerly clear dead registers and the accumulator before populating live
        // values from the merge state. Skip dummy compilation units used by
        // SubgraphBase, where labels only merge modified variables and dominating
        // variables must remain intact in variable_frame.
        if !unit.is_dummy() {
            let mut reg: i32 = 0;
            while reg < unit.register_count() {
                *self.frame.index_mut(Register::new(reg)).m() = Ptr::null();
                reg += 1;
            }
            *self.frame.index_mut(Register::virtual_accumulator()).m() = Ptr::null();
        }
        state.frame_state().for_each_value(unit, move |value: Ptr<ValueNode>, reg: Register| {
            *self.frame.index_mut(reg).m() = value;
        });
        if preserve_known_node_aspects {
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(state.clone_known_node_aspects()).0));
        } else {
            // Move "what we know" across without copying -- we can safely mutate it
            // now, as we won't be entering this merge point again.
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(state.take_known_node_aspects()).0));
        }
    }
}

impl MergePointInterpreterFrameState {
    pub unsafe fn make(
        info: Ptr<MaglevCompilationUnit>,
        state: Ptr<InterpreterFrameState>,
        merge_offset: i32,
        predecessor_count: i32,
        predecessor: Ptr<BasicBlock>,
        liveness: Ptr<BytecodeLivenessState>,
        context_scope_info: ContextScopeInfo,
    ) -> Ptr<Self> {
        let merge_state = info.zone().make_merge_point_interpreter_frame_state(
            info,
            merge_offset,
            predecessor_count,
            1,
            info.zone().allocate_array::<Ptr<BasicBlock>>(predecessor_count as usize),
            BasicBlockType::Default,
            liveness,
            context_scope_info,
        );
        let mut i: i32 = 0;
        merge_state.frame_state.for_each_value_mut(info, {
            let i = i.p();
            move |entry: Ptr<Ptr<ValueNode>>, reg: Register| {
                *entry.m() = state.get(reg);
                // Initialise the alternatives list and cache the alternative
                // representations of the node.
                let per_predecessor_alternatives = merge_state.per_predecessor_alternatives.offset(*i as isize);
                per_predecessor_alternatives.construct();
                (*per_predecessor_alternatives).add(info.zone().make(
                    MergePointInterpreterFrameStateAlternatives::new(
                        state.known_node_aspects().try_get_info_for(*entry),
                    ),
                ));
                *i.m() = (*i).wrapping_add(1);
            }
        });
        *merge_state.predecessors.add(0).m() = predecessor;
        merge_state
            .known_node_aspects
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped((*state.known_node_aspects()).clone()).0));
        merge_state.m().context_scope_info = context_scope_info;
        merge_state
    }

    pub unsafe fn set_context_scope_info(&self, scope_info: ContextScopeInfo) {
        if V8_FLAGS.trace_maglev_scope_info.to_value() {
            if scope_info.has_value() {
                print_str(
                    print_str(
                        print_object_ref(
                            print_str(cout.p(), c"  [ScopeInfo] set_context_scope_info: ".p()),
                            scope_info.value().base.base,
                        ),
                        c" at merge point ".p(),
                    )
                    .shl_i32(self.merge_offset()),
                    c"\n".p(),
                );
            } else {
                print_str(
                    print_str(cout.p(), c"  [ScopeInfo] set_context_scope_info: <empty> at merge point ".p())
                        .shl_i32(self.merge_offset()),
                    c"\n".p(),
                );
            }
        }
        self.m().context_scope_info = scope_info;
    }

    pub unsafe fn set_is_resumable_loop(&self, graph: Ptr<Graph>) {
        graph.set_may_have_unreachable_blocks(true);
        self.m().bitfield = <BitField<bool, 2, 1>>::update::<
            { <BitField<bool, 2, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_2 },
        >(self.bitfield, true);
    }

    pub unsafe fn new_for_loop(
        info: Ptr<MaglevCompilationUnit>,
        is_inline: bool,
        graph: Ptr<Graph>,
        merge_offset: i32,
        predecessor_count: i32,
        liveness: Ptr<BytecodeLivenessState>,
        loop_info: Ptr<LoopInfo>,
        has_been_peeled: bool,
    ) -> Ptr<LoopMergePointInterpreterFrameState> {
        let state = info.zone().make_loop_merge_point_interpreter_frame_state(
            info,
            merge_offset,
            predecessor_count,
            0,
            info.zone().allocate_array::<Ptr<BasicBlock>>(predecessor_count as usize),
            liveness,
        );
        state.m().bitfield = <BitField<bool, 3, 1>>::update::<
            { <BitField<bool, 3, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_3 },
        >(state.bitfield, has_been_peeled);
        if loop_info.resumable() && !is_inline && !graph.is_osr() {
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
            state
                .known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(KnownNodeAspects::make(graph.kna_pool())).0));
            state.set_is_resumable_loop(graph);
        }
        let assignments = loop_info.assignments();
        let frame_state = state.frame_state.p();
        let mut i: i32 = 0;
        frame_state.for_each_parameter_mut(info, {
            let i = i.p();
            move |entry: Ptr<Ptr<ValueNode>>, reg: Register| {
                *entry.m() = Ptr::null();
                if assignments.contains_parameter(reg.to_parameter_index()) {
                    *entry.m() = state.new_loop_phi(info.zone(), reg);
                } else if state.is_resumable_loop() {
                    // Copy initial values out of the graph parameters. Resumable loops
                    // are never inlined, so those are the function's own parameters.
                    rt::dcheck!(!is_inline);
                    *entry.m() = *graph.parameters().index_mut(reg.to_parameter_index() as usize);
                    // Initialise the alternatives list for this value.
                    state.per_predecessor_alternatives.offset(*i as isize).construct();
                    // DCHECK(entry->Is<InitialValue>());
                }
                *i.m() = (*i).wrapping_add(1);
            }
        });
        *frame_state.context_mut(info).m() = Ptr::null();
        if state.is_resumable_loop() {
            // While contexts are always the same at specific locations, resumable loops
            // do have different nodes to set the context across resume points. Create a
            // phi for them.
            let context_phi = state.new_loop_phi(info.zone(), Register::current_context());
            *frame_state.context_mut(info).m() = context_phi;
        }
        frame_state.for_each_local_mut(info, move |entry: Ptr<Ptr<ValueNode>>, reg: Register| {
            *entry.m() = Ptr::null();
            if assignments.contains_local(reg.index()) {
                *entry.m() = state.new_loop_phi(info.zone(), reg);
            }
        });
        rt::dcheck!(!frame_state.liveness().accumulator_is_live());
        state
    }

    pub unsafe fn new_for_peel(
        info: Ptr<MaglevCompilationUnit>,
        template_state: Ptr<Self>,
        predecessors: Ptr<Ptr<BasicBlock>>,
        predecessor_count: i32,
    ) -> Ptr<Self> {
        rt::dcheck!(predecessor_count >= 1);
        let state = info.zone().make_merge_point_interpreter_frame_state(
            info,
            template_state.merge_offset(),
            predecessor_count,
            predecessor_count,
            predecessors,
            BasicBlockType::Default,
            template_state.frame_state.liveness(),
            template_state.context_scope_info,
        );
        state.frame_state.for_each_value_mut(info, move |dst: Ptr<Ptr<ValueNode>>, reg: Register| {
            *dst.m() = template_state.frame_state.get_value_of(reg, info);
        });
        if !eq_unique_ptr(template_state.known_node_aspects, Ptr::null()) {
            state.known_node_aspects.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped((*template_state.known_node_aspects.arrow()).clone()).0,
            ));
        }
        state
    }

    pub unsafe fn new_for_catch_block(
        unit: Ptr<MaglevCompilationUnit>,
        liveness: Ptr<BytecodeLivenessState>,
        handler_offset: i32,
        was_used: bool,
        context_register: Register,
        graph: Ptr<Graph>,
        context_scope_info: ContextScopeInfo,
    ) -> Ptr<Self> {
        let zone = unit.zone();
        let state = zone.make_merge_point_interpreter_frame_state(
            unit,
            handler_offset,
            0,
            0,
            Ptr::null(),
            if was_used { BasicBlockType::ExceptionHandlerStart } else { BasicBlockType::UnusedExceptionHandlerStart },
            liveness,
            context_scope_info,
        );
        let frame_state = state.frame_state.p();
        // If the accumulator is live, the ExceptionPhi associated to it is the
        // first one in the block. That ensures it gets kReturnValue0 in the
        // register allocator. See
        // StraightForwardRegisterAllocator::allocate_registers.
        if frame_state.liveness().accumulator_is_live() {
            *frame_state.accumulator_mut(unit).m() = state.new_exception_phi(zone, Register::virtual_accumulator());
        }
        frame_state.for_each_register(unit, |entry: Ptr<Ptr<ValueNode>>, reg: Register| {
            *entry.m() = Ptr::null();
        });
        *state.catch_block_context_register_value().m() = context_register;
        state
    }

    pub unsafe fn construct(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: Ptr<Ptr<BasicBlock>>,
        type_: BasicBlockType,
        liveness: Ptr<BytecodeLivenessState>,
        context_scope_info: ContextScopeInfo,
    ) {
        self.m().unit = info;
        self.m().predecessor_count = predecessor_count as u32;
        self.m().predecessors_so_far = predecessors_so_far as u32;
        self.m().bitfield = <BitField<BasicBlockType, 0, 2>>::encode(type_)
            | <BitField<bool, 4, 1>>::encode::<{ BIT_FIELD_SHIFT_4 }>(info.is_inline());
        self.m().merge_offset = merge_offset;
        self.m().predecessors = predecessors;
        self.phis.construct();
        self.m().frame_state = CompactInterpreterFrameState::new(info, liveness);
        self.m().known_node_aspects =
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::from_ptrrtcvoid(Ptr::null());
        self.m().context_scope_info = context_scope_info;
        self.m().per_predecessor_alternatives =
            if matches!(type_, BasicBlockType::ExceptionHandlerStart | BasicBlockType::UnusedExceptionHandlerStart) {
                Ptr::null()
            } else {
                info.zone().allocate_array::<ThreadedListBase<MergePointInterpreterFrameStateAlternatives>>(
                    self.frame_state.size(info),
                )
            };
        self.m().register_state = Ptr::null();
    }
}

pub unsafe fn print_before_merge(
    graph: Ptr<Graph>,
    is_tracing: bool,
    current_value: Ptr<ValueNode>,
    unmerged_value: Ptr<ValueNode>,
    reg: Register,
    kna: Ptr<KnownNodeAspects>,
) {
    if !is_tracing {
        return;
    }
    rt::object!(logger = TraceLogger::construct(Tracer::new(graph.compilation_info())));
    {
        rt::temp!(t, string);
        logger
            .shl_i8::<3>(Ptr::new(rt::literal(b"  \0")))
            .shl_string({
                reg.to_string(t.p());
                t.live()
            })
            .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
            .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(current_value.base.base.p())))
            .shl_i8::<2>(Ptr::new(rt::literal(b"<\0")));
    }
    if !kna.is_null() && !current_value.is_null() {
        let cur_info = kna.try_get_info_for(current_value);
        if !cur_info.is_null() {
            logger.shl_2::<Ptr<NodeType>>(Ptr::to(&mut cur_info.type_()));
            if cur_info.possible_maps_are_known() {
                logger.shl_i8::<2>(Ptr::new(rt::literal(b" \0"))).shl(cur_info.possible_maps().size());
            }
        }
    }
    logger
        .shl_i8::<6>(Ptr::new(rt::literal(b"> <- \0")))
        .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(unmerged_value.base.base.p())))
        .shl_i8::<2>(Ptr::new(rt::literal(b"<\0")));
    if !kna.is_null() && !current_value.is_null() {
        let in_info = kna.try_get_info_for(unmerged_value);
        if !in_info.is_null() {
            logger.shl_2::<Ptr<NodeType>>(Ptr::to(&mut in_info.type_()));
            if in_info.possible_maps_are_known() {
                logger.shl_i8::<2>(Ptr::new(rt::literal(b" \0"))).shl(in_info.possible_maps().size());
            }
        }
    }
    logger.shl_i8::<2>(Ptr::new(rt::literal(b">\0")));
}

pub unsafe fn print_after_merge(
    graph: Ptr<Graph>,
    is_tracing: bool,
    merged_value: Ptr<ValueNode>,
    kna: Ptr<KnownNodeAspects>,
) {
    if !is_tracing {
        return;
    }
    rt::object!(logger = TraceLogger::construct(Tracer::new(graph.compilation_info())));
    logger
        .shl_i8::<5>(Ptr::new(rt::literal(b" => \0")))
        .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(merged_value.base.base.p())))
        .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
        .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(merged_value.base.base.p(), false, false)))
        .shl_i8::<2>(Ptr::new(rt::literal(b"<\0")));
    if !kna.is_null() {
        let out_info = kna.try_get_info_for(merged_value);
        if !out_info.is_null() {
            logger.shl_2::<Ptr<NodeType>>(Ptr::to(&mut out_info.type_()));
            if out_info.possible_maps_are_known() {
                logger.shl_i8::<2>(Ptr::new(rt::literal(b" \0"))).shl(out_info.possible_maps().size());
            }
        }
    }
    logger.shl_i8::<2>(Ptr::new(rt::literal(b">\0")));
}

impl MergePointInterpreterFrameState {
    pub unsafe fn merge_phis(
        &self,
        graph: Ptr<Graph>,
        is_tracing: bool,
        compilation_unit: Ptr<MaglevCompilationUnit>,
        unmerged: Ptr<InterpreterFrameState>,
        predecessor: Ptr<BasicBlock>,
        optimistic_loop_phis: bool,
    ) {
        let mut i: i32 = 0;
        self.frame_state.for_each_value_mut(compilation_unit, {
            let i = i.p();
            move |value: Ptr<Ptr<ValueNode>>, reg: Register| {
                print_before_merge(graph, is_tracing, *value, unmerged.get(reg), reg, self.known_node_aspects.get());
                *value.m() = self.merge_value(
                    graph,
                    reg,
                    unmerged.known_node_aspects_mut(),
                    *value,
                    unmerged.get(reg),
                    self.per_predecessor_alternatives.offset(*i as isize),
                    optimistic_loop_phis,
                );
                print_after_merge(graph, is_tracing, *value, self.known_node_aspects.get());
                *i.m() = (*i).wrapping_add(1);
            }
        });
    }

    pub unsafe fn initialize_loop(
        &self,
        graph: Ptr<Graph>,
        is_tracing: bool,
        compilation_unit: Ptr<MaglevCompilationUnit>,
        unmerged: Ptr<InterpreterFrameState>,
        predecessor: Ptr<BasicBlock>,
        context_scope_info: ContextScopeInfo,
        optimistic_initial_state: bool,
        loop_effects: Ptr<LoopEffects>,
    ) {
        rt::dcheck!(self.is_unmerged_loop());
        self.m().context_scope_info = context_scope_info;
        // DCHECK_IMPLIES(optimistic_initial_state, v8_flags.maglev_optimistic_peeled_loops);
        rt::dcheck!(self.predecessor_count > 1);
        rt::dcheck!(self.predecessors_so_far == 0);
        *self.predecessors.offset(self.predecessors_so_far as isize).m() = predecessor;
        // DCHECK_NULL(known_node_aspects);
        rt::dcheck!(self.is_unmerged_loop());
        rt::dcheck!(self.predecessors_so_far == 0);
        self.known_node_aspects.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                unmerged.known_node_aspects_mut().clone_for_loop_header(optimistic_initial_state, loop_effects),
            )
            .0,
        ));
        self.as_loop_header().initialize_loop_effect_epoch(self.known_node_aspects.deref());
        let info = compilation_unit.info();
        if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(info)));
            t.shl_2(TraceColor::INFO)
                .shl_i8::<14>(Ptr::new(rt::literal(b"Initializing \0")))
                .shl_3::<Ptr<i8>, _>(if optimistic_initial_state {
                    c"optimistic ".p()
                } else {
                    Ptr::new(rt::EMPTY.as_ptr())
                })
                .shl_i8::<14>(Ptr::new(rt::literal(b"loop state...\0")));
        }
        self.merge_phis(graph, is_tracing, compilation_unit, unmerged, predecessor, optimistic_initial_state);
        self.m().predecessors_so_far = 1;
    }

    pub unsafe fn initialize_with_basic_block(&self, block: Ptr<BasicBlock>) {
        let begin = self.phis.begin_mut();
        let end = self.phis.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            phi.set_owner(block);
            begin.inc();
        }
    }

    /// Merges an unmerged framestate with a possibly merged framestate into |this|
    /// framestate.
    pub unsafe fn merge(
        &self,
        graph: Ptr<Graph>,
        is_tracing: bool,
        compilation_unit: Ptr<MaglevCompilationUnit>,
        unmerged: Ptr<InterpreterFrameState>,
        predecessor: Ptr<BasicBlock>,
        context_scope_info: ContextScopeInfo,
    ) {
        rt::dcheck!(self.predecessor_count > 1);
        check_lt!(self.predecessors_so_far, self.predecessor_count, c"predecessors_so_far_ < predecessor_count_");
        *self.predecessors.offset(self.predecessors_so_far as isize).m() = predecessor;
        if eq_unique_ptr(self.known_node_aspects, Ptr::null()) {
            self.initialize_loop(
                graph,
                is_tracing,
                compilation_unit,
                unmerged,
                predecessor,
                context_scope_info,
                false,
                Ptr::null(),
            );
            return;
        }
        if !self.has_context_scope_info() {
            self.set_context_scope_info(context_scope_info);
        }
        // Where two values meet in a phi, collect the possible maps that the phi will
        // have. This has to happen before the merge below, which drops the maps of
        // all values that only one of the two sides knows.
        rt::object!(SmallVector<PhiMaps, 4>, phi_maps = <SmallVector<PhiMaps, 4>>::construct());
        if !self.is_loop() && !self.is_exception_handler() {
            let unmerged_aspects = unmerged.known_node_aspects_mut();
            let mut side_effects_require_invalidation = false;
            self.frame_state.for_each_value_mut_2(compilation_unit, {
                let side_effects_require_invalidation = side_effects_require_invalidation.p();
                move |merged: Ptr<ValueNode>, reg: Register| {
                    let incoming = unmerged.get(reg);
                    if merged == incoming {
                        return;
                    }
                    let merged_info = self.known_node_aspects.try_get_info_for(merged);
                    if merged_info.is_null() || !merged_info.possible_maps_are_known() {
                        return;
                    }
                    let incoming_info = unmerged_aspects.try_get_info_for(incoming);
                    if incoming_info.is_null() || !incoming_info.possible_maps_are_known() {
                        return;
                    }
                    let phi = PhiMaps { owner: reg, info: NodeInfo::new() };
                    phi.info.set_type_and_maps_from(merged_info);
                    phi.info.merge_type_and_maps(incoming_info, graph.zone(), side_effects_require_invalidation);
                    phi_maps.push_back(phi);
                }
            });
        }
        self.known_node_aspects.merge(unmerged.known_node_aspects_mut(), graph.zone());
        if is_tracing {
            {
                rt::object!(t = TraceLogger::construct(Tracer::new(graph.compilation_info())));
                t.shl_2(TraceColor::INFO).shl_i8::<11>(Ptr::new(rt::literal(b"Merging...\0")));
            }
            self.print_virtual_objects(graph.compilation_info(), *unmerged.virtual_objects());
        }
        self.merge_phis(
            graph,
            is_tracing,
            compilation_unit,
            unmerged,
            predecessor,
            /* optimistic_loop_phis= */ false,
        );
        for phi in rt::each(phi_maps.begin_mut(), phi_maps.end_mut()) {
            self.known_node_aspects.record_phi_info(
                graph.broker(),
                (*self.frame_state.get_value_of(phi.owner, compilation_unit)).cast_mut::<Phi>(),
                phi.info.p(),
            );
        }
        self.m().predecessors_so_far = self.predecessors_so_far.wrapping_add(1);
        rt::dcheck!(self.predecessors_so_far <= self.predecessor_count);
    }
}

/// Where two values meet in a phi, collect the possible maps that the phi will
/// have. This has to happen before the merge below, which drops the maps of
/// all values that only one of the two sides knows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiMaps {
    pub owner: Register,
    pub info: NodeInfo,
}

impl LoopMergePointInterpreterFrameState {
    /// Merges an unmerged framestate with a possibly merged framestate into |this|
    /// framestate.
    pub unsafe fn merge_loop(
        &self,
        graph: Ptr<Graph>,
        is_tracing: bool,
        compilation_unit: Ptr<MaglevCompilationUnit>,
        loop_end_state: Ptr<InterpreterFrameState>,
        loop_end_block: Ptr<BasicBlock>,
        backedge_deopt_frame: Ptr<DeoptFrame>,
    ) {
        // This should be the last predecessor we try to merge.
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count.wrapping_sub(1));
        rt::dcheck!(MergePointInterpreterFrameState::is_unmerged_loop(self));
        *self.predecessors.offset(self.predecessor_count.wrapping_sub(1) as isize).m() = loop_end_block;
        if !self.is_resumable_loop()
            && (graph.compilation_info().is_turbolev()
                || graph.compilation_info().flags().is_non_eager_inlining_enabled)
        {
            self.backedge_known_node_aspects.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped((*loop_end_state.known_node_aspects_mut()).clone()).0,
            ));
        }
        self.m().backedge_deopt_frame = backedge_deopt_frame;
        let info = compilation_unit.info();
        if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(info)));
            t.shl_2(TraceColor::INFO).shl_i8::<25>(Ptr::new(rt::literal(b"Merging loop backedge...\0")));
        }
        self.frame_state.for_each_value_mut_2(compilation_unit, move |value: Ptr<ValueNode>, reg: Register| {
            print_before_merge(graph, is_tracing, value, loop_end_state.get(reg), reg, self.known_node_aspects.get());
            self.merge_loop_value(
                graph,
                is_tracing,
                reg,
                loop_end_state.known_node_aspects_mut(),
                value,
                loop_end_state.get(reg),
            );
            print_after_merge(graph, is_tracing, value, self.known_node_aspects.get());
        });
        self.m().predecessors_so_far = self.predecessors_so_far.wrapping_add(1);
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count);
        // Non-optimistic loops already transferred known_node_aspects to the loop
        // header block via take_known_node_aspects() in process_merge_point.
        // DCHECK_NULL(known_node_aspects);
    }

    /// Merges a frame-state that might not be mergable, in which case we need to
    /// re-compile the loop again. Calls finish_block only if the merge succeeded.
    pub unsafe fn try_merge_loop(
        &self,
        broker: Ptr<JSHeapBroker>,
        graph: Ptr<Graph>,
        is_tracing: bool,
        compilation_unit: Ptr<MaglevCompilationUnit>,
        loop_end_state: Ptr<InterpreterFrameState>,
        finish_block: Ptr<function_3<*mut BasicBlock>>,
        backedge_deopt_frame: Ptr<DeoptFrame>,
    ) -> bool {
        // This should be the last predecessor we try to merge.
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count.wrapping_sub(1));
        rt::dcheck!(MergePointInterpreterFrameState::is_unmerged_loop(self));
        // DCHECK_NOT_NULL(known_node_aspects);
        // DCHECK(v8_flags.maglev_optimistic_peeled_loops);
        // TODO(olivf): This could be done faster by consulting loop_effects
        if !loop_end_state.known_node_aspects_mut().is_compatible_with_loop_header(self.known_node_aspects.deref()) {
            let info = compilation_unit.info();
            if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
                rt::object!(t = TraceLogger::construct(Tracer::new(info)));
                t.shl_2(TraceColor::Red)
                    .shl_i8::<41>(Ptr::new(rt::literal(b"Merging failed, peeling loop instead... \0")));
            }
            return false;
        }
        let mut phis_can_merge = true;
        self.frame_state.for_each_value_mut_2(compilation_unit, {
            let phis_can_merge = phis_can_merge.p();
            move |value: Ptr<ValueNode>, reg: Register| {
                if !value.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
                    return;
                }
                let phi = (*value).cast_mut::<Phi>();
                if !phi.is_loop_phi() {
                    return;
                }
                if phi.merge_state_mut() != self.p().cast() {
                    return;
                }
                let old_type = self.known_node_aspects.get_type_unchecked(broker, phi.cast());
                if old_type != node_type::UNKNOWN {
                    let new_type =
                        loop_end_state.known_node_aspects_mut().get_type_unchecked(broker, loop_end_state.get(reg));
                    // TODO(428667907): Ideally we should bail out early for the kNone type.
                    if !node_type_is(new_type, old_type, NodeTypeIsVariant::AllowNone) {
                        if V8_FLAGS.trace_maglev_loop_speeling.to_value() {
                            rt::object!(t = TraceLogger::construct(Tracer::new(compilation_unit.info())));
                            t.shl_i8::<14>(Ptr::new(rt::literal(b"Cannot merge \0")))
                                .shl_2(new_type.p())
                                .shl_i8::<7>(Ptr::new(rt::literal(b" into \0")))
                                .shl_2(old_type.p())
                                .shl_i8::<7>(Ptr::new(rt::literal(b" for r\0")))
                                .shl(reg.index());
                        }
                        *phis_can_merge.m() = false;
                    }
                }
            }
        });
        if !phis_can_merge {
            return false;
        }
        if !self.is_resumable_loop()
            && (graph.compilation_info().is_turbolev()
                || graph.compilation_info().flags().is_non_eager_inlining_enabled)
        {
            self.backedge_known_node_aspects.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped((*loop_end_state.known_node_aspects_mut()).clone()).0,
            ));
        }
        self.m().backedge_deopt_frame = backedge_deopt_frame;
        let loop_end_block = finish_block.call_2();
        let input = self.predecessor_count.wrapping_sub(1) as i32;
        loop_end_block.set_predecessor_id(input);
        *self.predecessors.offset(input as isize).m() = loop_end_block;
        let info = compilation_unit.info();
        if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(info)));
            t.shl_2(TraceColor::Red)
                .shl_i8::<49>(Ptr::new(rt::literal(b"Next peeling not needed due to compatible state.\0")));
        }
        self.frame_state.for_each_value_mut_2(compilation_unit, move |value: Ptr<ValueNode>, reg: Register| {
            print_before_merge(graph, is_tracing, value, loop_end_state.get(reg), reg, self.known_node_aspects.get());
            self.merge_loop_value(
                graph,
                is_tracing,
                reg,
                loop_end_state.known_node_aspects_mut(),
                value,
                loop_end_state.get(reg),
            );
            print_after_merge(graph, is_tracing, value, self.known_node_aspects.get());
        });
        self.m().predecessors_so_far = self.predecessors_so_far.wrapping_add(1);
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count);
        self.clear_known_node_aspects();
        true
    }
}

impl MergePointInterpreterFrameState {
    /// Merges an unmerged framestate into a possibly merged framestate at the
    /// start of the target catchblock.
    pub unsafe fn merge_throw(
        &self,
        graph: Ptr<Graph>,
        is_tracing: bool,
        handler_frame: Ptr<InterpreterFrameState>,
        known_node_aspects: Ptr<KnownNodeAspects>,
        handler_unit: Ptr<MaglevCompilationUnit>,
    ) {
        // We don't count total predecessors on exception handlers, but we do want to
        // special case the first predecessor so we do count predecessors_so_far
        rt::dcheck!(self.predecessor_count == 0);
        rt::dcheck!(self.is_exception_handler());
        let info = handler_unit.info();
        if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(info)));
            t.shl_2(TraceColor::INFO)
                .shl_i8::<33>(Ptr::new(rt::literal(b"Merging into exception handler @\0")))
                .shl_ptr(self.p());
        }
        self.print_virtual_objects(info, *known_node_aspects.virtual_objects());
        if eq_unique_ptr(self.known_node_aspects, Ptr::null()) {
            rt::dcheck!(self.predecessors_so_far == 0);
            self.known_node_aspects
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped((*known_node_aspects).clone()).0));
        } else {
            self.known_node_aspects.merge(known_node_aspects, graph.zone());
        }
        self.frame_state.for_each_parameter_mut(handler_unit, move |value: Ptr<Ptr<ValueNode>>, reg: Register| {
            print_before_merge(graph, is_tracing, *value, handler_frame.get(reg), reg, self.known_node_aspects.get());
            *value.m() =
                self.merge_value(graph, reg, known_node_aspects, *value, handler_frame.get(reg), Ptr::null(), false);
            print_after_merge(graph, is_tracing, *value, self.known_node_aspects.get());
        });
        self.frame_state.for_each_local_mut(handler_unit, move |value: Ptr<Ptr<ValueNode>>, reg: Register| {
            print_before_merge(graph, is_tracing, *value, handler_frame.get(reg), reg, self.known_node_aspects.get());
            *value.m() =
                self.merge_value(graph, reg, known_node_aspects, *value, handler_frame.get(reg), Ptr::null(), false);
            print_after_merge(graph, is_tracing, *value, self.known_node_aspects.get());
        });
        // Pick out the context value from the incoming registers.
        // TODO(leszeks): This should be the same for all incoming states, but we lose
        // the identity for generator-restored context. If generator value restores
        // were handled differently, we could avoid emitting a Phi here.
        let context = self.frame_state.context_mut(handler_unit);
        print_before_merge(
            graph,
            is_tracing,
            *context,
            handler_frame.get(*self.catch_block_context_register_value()),
            *self.catch_block_context_register_value(),
            self.known_node_aspects.get(),
        );
        *context.m() = self.merge_value(
            graph,
            *self.catch_block_context_register_value(),
            known_node_aspects,
            *context,
            handler_frame.get(*self.catch_block_context_register_value()),
            Ptr::null(),
            false,
        );
        print_after_merge(graph, is_tracing, *context, self.known_node_aspects.get());
        self.m().predecessors_so_far = self.predecessors_so_far.wrapping_add(1);
    }
}

pub unsafe fn from_int32_to_tagged(
    graph: Ptr<Graph>,
    node_type: NodeType,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    rt::dcheck!(value.is_int32());
    rt::dcheck!(!NodeBase::is_conversion(&*value));
    if value.is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>() {
        let constant = (*value).cast_mut::<Int32Constant>().value();
        if Smi::is_valid(constant) {
            return graph.get_smi_constant(constant).base.base.base.base.p();
        }
    }
    let tagged: Ptr<ValueNode> = if value.is::<{ NodeBase::OPCODE_OF_STRING_LENGTH as u16 }>()
        || value.is::<{ NodeBase::OPCODE_OF_BUILTIN_STRING_PROTOTYPE_CHAR_CODE_OR_CODE_POINT_AT as u16 }>()
    {
        const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32, "String length must fit into a Smi") };
        NodeBase::make::<UnsafeSmiTagInt32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }>(
            graph.zone(),
            initializer_list::of(&[value]),
        )
        .cast()
    } else if node_type_is_smi(node_type, NodeTypeIsVariant::AllowNone) {
        // For known Smis, we can tag without a check.
        NodeBase::make::<UnsafeSmiTagInt32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }>(
            graph.zone(),
            initializer_list::of(&[value]),
        )
        .cast()
    } else {
        NodeBase::make_number_conversion_mode::<Int32ToNumber, { NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>(
            graph.zone(),
            initializer_list::of(&[value]),
            Ptr::to(&mut NumberConversionMode::CanonicalizeSmi),
        )
        .cast()
    };
    predecessor.nodes().push_back(Ptr::to(&mut tagged.cast()));
    tagged.set_owner(predecessor);
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node(tagged.base.base.p());
    }
    tagged
}

pub unsafe fn from_uint32_to_tagged(
    graph: Ptr<Graph>,
    node_type: NodeType,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    rt::dcheck!(value.is_uint32());
    rt::dcheck!(!NodeBase::is_conversion(&*value));
    let tagged: Ptr<ValueNode> = if node_type_is_smi(node_type, NodeTypeIsVariant::AllowNone) {
        NodeBase::make::<UnsafeSmiTagUint32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32 as u16 }>(
            graph.zone(),
            initializer_list::of(&[value]),
        )
        .cast()
    } else {
        NodeBase::make::<Uint32ToNumber, 8, { NodeBase::OPCODE_OF_UINT32_TO_NUMBER as u16 }>(
            graph.zone(),
            initializer_list::of(&[value]),
        )
        .cast()
    };
    predecessor.nodes().push_back(Ptr::to(&mut tagged.cast()));
    tagged.set_owner(predecessor);
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node(tagged.base.base.p());
    }
    tagged
}

pub unsafe fn from_int_ptr_to_tagged(
    graph: Ptr<Graph>,
    node_type: NodeType,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    rt::dcheck!(matches!(NodeBase::properties(&*value).value_representation(), ValueRepresentation::IntPtr));
    rt::dcheck!(!NodeBase::is_conversion(&*value));
    let tagged = NodeBase::make::<IntPtrToNumber, 8, { NodeBase::OPCODE_OF_INT_PTR_TO_NUMBER as u16 }>(
        graph.zone(),
        initializer_list::of(&[value]),
    )
    .cast::<ValueNode>();
    predecessor.nodes().push_back(Ptr::to(&mut tagged.cast()));
    tagged.set_owner(predecessor);
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node(tagged.base.base.p());
    }
    tagged
}

pub unsafe fn from_float64_to_tagged(
    graph: Ptr<Graph>,
    node_type: NodeType,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    rt::dcheck!(value.is_float64());
    rt::dcheck!(!NodeBase::is_conversion(&*value));
    // Create a tagged version, and insert it at the end of the predecessor.
    let tagged = NodeBase::make_number_conversion_mode::<
        Float64ToTagged,
        { NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED as u16 },
    >(
        graph.zone(), initializer_list::of(&[value]), Ptr::to(&mut NumberConversionMode::CanonicalizeSmi)
    )
    .cast::<ValueNode>();
    predecessor.nodes().push_back(Ptr::to(&mut tagged.cast()));
    tagged.set_owner(predecessor);
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node(tagged.base.base.p());
    }
    tagged
}

pub unsafe fn from_holey_float64_to_tagged(
    graph: Ptr<Graph>,
    node_type: NodeType,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    rt::dcheck!(value.is_holey_float64());
    rt::dcheck!(!NodeBase::is_conversion(&*value));
    // Create a tagged version, and insert it at the end of the predecessor.
    let tagged =
        NodeBase::make_number_conversion_mode::<
            HoleyFloat64ToTagged,
            { NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED as u16 },
        >(graph.zone(), initializer_list::of(&[value]), Ptr::to(&mut NumberConversionMode::CanonicalizeSmi))
        .cast::<ValueNode>();
    predecessor.nodes().push_back(Ptr::to(&mut tagged.cast()));
    tagged.set_owner(predecessor);
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node(tagged.base.base.p());
    }
    tagged
}

pub unsafe fn non_tagged_to_tagged(
    graph: Ptr<Graph>,
    node_type: NodeType,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    match value.properties().value_representation() {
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
    graph: Ptr<Graph>,
    known_node_aspects: Ptr<KnownNodeAspects>,
    value: Ptr<ValueNode>,
    predecessor: Ptr<BasicBlock>,
) -> Ptr<ValueNode> {
    if value.is_tagged() {
        return value;
    }
    let info = known_node_aspects.try_get_info_for(value);
    if !info.is_null() {
        let alt = info.alternative().tagged();
        if !alt.is_null() {
            return alt;
        }
    }
    non_tagged_to_tagged(graph, if !info.is_null() { info.type_() } else { node_type::UNKNOWN }, value, predecessor)
}

impl MergePointInterpreterFrameState {
    pub unsafe fn alternative_type(&self, alt: Ptr<MergePointInterpreterFrameStateAlternatives>) -> NodeType {
        if alt.is_null() {
            return node_type::UNKNOWN;
        }
        alt.node_type()
    }

    pub unsafe fn merge_value(
        &self,
        graph: Ptr<Graph>,
        mut owner: Register,
        unmerged_aspects: Ptr<KnownNodeAspects>,
        merged: Ptr<ValueNode>,
        mut unmerged: Ptr<ValueNode>,
        per_predecessor_alternatives: Ptr<ThreadedListBase<MergePointInterpreterFrameStateAlternatives>>,
        optimistic_loop_phis: bool,
    ) -> Ptr<ValueNode> {
        // If the merged node is null, this is a pre-created loop header merge
        // frame will null values for anything that isn't a loop Phi.
        if merged.is_null() {
            rt::dcheck!(self.is_exception_handler() || self.is_unmerged_loop());
            rt::dcheck!(self.predecessors_so_far == 0);
            // Initialise the alternatives list and cache the alternative
            // representations of the node.
            if !per_predecessor_alternatives.is_null() {
                per_predecessor_alternatives.construct();
                (*per_predecessor_alternatives).add(graph.zone().make(
                    MergePointInterpreterFrameStateAlternatives::new(unmerged_aspects.try_get_info_for(unmerged)),
                ));
                // DCHECK(is_exception_handler());
            }
            return unmerged;
        }
        let update_loop_phi_type = move |result: Ptr<Phi>, unmerged_type: NodeType| {
            rt::dcheck!(result.is_loop_phi());
            if self.predecessors_so_far == 0 {
                // For loop Phis, `type` is always Unknown until the backedge has been
                // bound, so there is no point in updating it here.
                result.set_post_loop_type(unmerged_type);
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
                    result.set_type(initial_optimistic_type);
                }
            } else {
                if optimistic_loop_phis {
                    let node_info = self.known_node_aspects.try_get_mutable_info_for(result.cast());
                    if !node_info.is_null() {
                        node_info.union_type(unmerged_type);
                    }
                    result.merge_type(unmerged_type);
                }
                result.merge_post_loop_type(unmerged_type);
            }
        };
        let mut result = merged.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if !result.is_null() && result.merge_state_mut() == self.p() {
            // It's possible that merged == unmerged at this point since loop-phis are
            // not dropped if they are only assigned to themselves in the loop.
            rt::dcheck!(result.owner().eq(owner));
            // Don't set inputs on exception phis.
            rt::dcheck!(result.is_exception_phi() == self.is_exception_handler());
            if self.is_exception_handler() {
                // If an inlined allocation flows to an exception phi, we should consider
                // as an use.
                if unmerged.is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>() {
                    unmerged.add_use();
                }
                return result.cast();
            }
            let unmerged_type = unmerged_aspects.get_type_unchecked(graph.broker(), unmerged);
            if result.is_loop_phi() {
                update_loop_phi_type(result, unmerged_type);
            } else {
                result.merge_type(unmerged_type);
            }
            unmerged = ensure_tagged(
                graph,
                unmerged_aspects,
                unmerged,
                *self.predecessors.offset(self.predecessors_so_far as isize),
            );
            result.set_input(self.predecessors_so_far as i32, unmerged);
            return result.cast();
        }
        if merged == unmerged {
            // Cache the alternative representations of the unmerged node.
            if !per_predecessor_alternatives.is_null() {
                // DCHECK_EQ(per_predecessor_alternatives->length_for_test(), predecessors_so_far);
                (*per_predecessor_alternatives).add(graph.zone().make(
                    MergePointInterpreterFrameStateAlternatives::new(unmerged_aspects.try_get_info_for(unmerged)),
                ));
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
        if self.is_exception_handler() {
            // ... and add an use if inputs are inlined allocation.
            if merged.is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>() {
                merged.add_use();
            }
            if unmerged.is::<{ NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>() {
                unmerged.add_use();
            }
            return self.new_exception_phi(graph.zone(), owner);
        }
        result = NodeBase::make_usize_with_2_args::<Phi, Ptr<Self>, Ptr<Register>, Ptr<Self>, _, 0, 0>(
            graph.zone(),
            self.predecessor_count as usize,
            Ptr::to(&mut { self.p() }),
            owner.p(),
        );
        if V8_FLAGS.trace_maglev_graph_building.to_value() {
            let mut i: u32 = 0;
            while i < self.predecessor_count {
                result.initialize_input_null(i as i32);
                i += 1;
            }
        }
        let merged_type = merged.get_static_type(graph.broker());
        let mut type_ = intersect_type(merged_type, self.alternative_type(per_predecessor_alternatives.first()));
        let is_tagged = merged.is_tagged();
        let mut i: i32 = 0;
        let begin = per_predecessor_alternatives.begin_mut();
        let end = per_predecessor_alternatives.end_mut();
        while !begin.eq(end) {
            let alt = *begin.deref();
            let mut tagged: Ptr<ValueNode> = if is_tagged { merged } else { alt.tagged_alternative() };
            if tagged.is_null() {
                rt::dcheck!(!alt.is_null());
                tagged = non_tagged_to_tagged(graph, alt.node_type(), merged, *self.predecessors.offset(i as isize));
            }
            result.set_input(i, tagged);
            type_ = union_type(type_, intersect_type(merged_type, self.alternative_type(alt)));
            i = i.wrapping_add(1);
            begin.inc();
        }
        rt::dcheck!(i as i128 == self.predecessors_so_far as i128);
        // Note: it's better to call GetType on {unmerged} before updating it with
        // ensure_tagged, since untagged nodes have a higher chance of having a
        // StaticType.
        let unmerged_type = unmerged_aspects.get_type_unchecked(graph.broker(), unmerged);
        unmerged = ensure_tagged(
            graph,
            unmerged_aspects,
            unmerged,
            *self.predecessors.offset(self.predecessors_so_far as isize),
        );
        result.set_input(self.predecessors_so_far as i32, unmerged);
        if result.is_loop_phi() {
            rt::dcheck!(result.is_unmerged_loop_phi());
            update_loop_phi_type(result, type_);
        } else {
            result.set_type(union_type(type_, unmerged_type));
        }
        self.phis.add(result);
        result.cast()
    }

    pub unsafe fn merge_loop_value(
        &self,
        graph: Ptr<Graph>,
        is_tracing: bool,
        owner: Register,
        unmerged_aspects: Ptr<KnownNodeAspects>,
        merged: Ptr<ValueNode>,
        mut unmerged: Ptr<ValueNode>,
    ) {
        let result = merged.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if result.is_null() || result.merge_state_mut() != self.p() {
            // Not a loop phi, we don't have to do anything.
            return;
        }
        rt::dcheck!(result.owner().eq(owner));
        let unmerged_type = unmerged_aspects.get_type_unchecked(graph.broker(), unmerged);
        unmerged = ensure_tagged(
            graph,
            unmerged_aspects,
            unmerged,
            *self.predecessors.offset(self.predecessors_so_far as isize),
        );
        result.set_input(self.predecessor_count.wrapping_sub(1) as i32, unmerged);
        result.merge_post_loop_type(unmerged_type);
        // We've just merged the backedge, which means that future uses of this Phi
        // will be after the loop, so we can now promote `post_loop_type` to the
        // regular `type`.
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count.wrapping_sub(1));
        result.promote_post_loop_type();
        let unmerged_phi = unmerged.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if !unmerged_phi.is_null() {
            // Propagating the `use_repr` from {result} to {unmerged_phi}.
            unmerged_phi.record_use_repr_hint(result.use_repr_hints(), false);
        } else {
            let call =
                unmerged.try_cast_mut::<CallKnownJSFunction, { NodeBase::OPCODE_OF_CALL_KNOWN_JS_FUNCTION as u16 }>();
            if !call.is_null() {
                call.record_use_repr_hint(result.use_repr_hints());
            }
        }
    }

    pub unsafe fn new_loop_phi(&self, zone: Ptr<Zone>, mut reg: Register) -> Ptr<ValueNode> {
        rt::dcheck!(self.predecessors_so_far == 0);
        // Create a new loop phi, which for now is empty.
        let result = NodeBase::make_usize_with_2_args::<Phi, Ptr<Self>, Ptr<Register>, Ptr<Self>, _, 0, 0>(
            zone,
            self.predecessor_count as usize,
            Ptr::to(&mut { self.p() }),
            reg.p(),
        );
        if V8_FLAGS.trace_maglev_graph_building.to_value() {
            let mut i: u32 = 0;
            while i < self.predecessor_count {
                result.initialize_input_null(i as i32);
                i += 1;
            }
        }
        self.phis.add(result);
        result.cast()
    }

    pub unsafe fn reduce_phi_predecessor_count(&self, num: u32) {
        let begin = self.phis.begin_mut();
        let end = self.phis.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            phi.reduce_input_count(num as i32);
            if self.predecessors_so_far == self.predecessor_count.wrapping_sub(1)
                && self.predecessor_count > 1
                && phi.is_loop_phi()
            {
                phi.promote_post_loop_type();
            }
            begin.inc();
        }
    }

    pub unsafe fn is_unreachable_by_forward_edge(&self) -> bool {
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count);
        // DCHECK_IMPLIES(is_loop(), predecessor_at(predecessor_count - 1)->control_node()->Is<JumpLoop>());
        match self.predecessor_count {
            0 => {
                // This happens after the back-edge of a resumable loop died at which
                // point we mark it non-looping.
                rt::dcheck!(!self.is_loop());
                true
            }
            1 => self.is_loop(),
            _ => false,
        }
    }

    pub unsafe fn is_unreachable(&self) -> bool {
        if self.is_exception_handler() {
            return false;
        }
        if self.is_resumable_loop() {
            return false;
        }
        self.is_unreachable_by_forward_edge()
    }

    pub unsafe fn remove_predecessor_at(&self, predecessor_id: i32) {
        // Only call this function if we have already process all merge points.
        rt::dcheck!(self.predecessors_so_far == self.predecessor_count);
        rt::dcheck!(self.predecessor_count > 0);
        // Shift predecessors by 1.
        let mut i = predecessor_id as u32;
        while i < self.predecessor_count.wrapping_sub(1) {
            *self.predecessors.offset(i as isize).m() = *self.predecessors.offset((i + 1) as isize);
            // Update cache in unconditional control node.
            let control = (*self.predecessors.offset(i as isize)).control_node();
            let unconditional_control = control.try_cast_mut_unconditional_control_node();
            if !unconditional_control.is_null() {
                rt::dcheck!(unconditional_control.predecessor_id() as i128 == (i + 1) as i128);
                unconditional_control.set_predecessor_id(i as i32);
            }
            i += 1;
        }
        // Remove Phi input of index predecessor_id.
        let range = self.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            rt::dcheck!(NodeBase::input_count(&*phi) as i128 == self.predecessor_count as i128);
            if !phi.input_mut(predecessor_id).node().is_null() {
                Ptr::to(&mut phi.input_mut(predecessor_id)).clear();
            }
            // Shift phi inputs by 1.
            let mut i = predecessor_id;
            while i < phi.input_count().wrapping_sub(1) {
                // Do not call change_input, since we don't want to update the use count.
                phi.move_input(i, i + 1);
                i += 1;
            }
            phi.reduce_input_count(1);
            begin.inc();
        }
        self.m().predecessor_count = self.predecessor_count.wrapping_sub(1);
        self.m().predecessors_so_far = self.predecessors_so_far.wrapping_sub(1);
    }

    pub unsafe fn print_virtual_objects(&self, info: Ptr<MaglevCompilationInfo>, from_ifs: VirtualObjectList) {
        if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
            rt::object!(t = TraceLogger::construct(Tracer::new(info)));
            t.shl_2(TraceColor::INFO)
                .shl_i8::<16>(Ptr::new(rt::literal(b"  - VOs (IFS): \0")))
                .shl_trace_virtual_objects(Ptr::to(&mut {
                    let mut v = rt::room!(TraceVirtualObjects);
                    v.virtual_objects = from_ifs.p();
                    v
                }));
        }
        if self.known_node_aspects.to_bool() {
            if V8_FLAGS.trace_maglev_graph_building.to_value() && info.is_tracing_enabled() {
                rt::object!(t = TraceLogger::construct(Tracer::new(info)));
                t.shl_2(TraceColor::INFO)
                    .shl_i8::<18>(Ptr::new(rt::literal(b"  - VOs (merge): \0")))
                    .shl_trace_virtual_objects(Ptr::to(&mut {
                        let mut v = rt::room!(TraceVirtualObjects);
                        v.virtual_objects = self.known_node_aspects.virtual_objects_mut();
                        v
                    }));
            }
        }
    }
}
