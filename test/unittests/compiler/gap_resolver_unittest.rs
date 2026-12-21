// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/gap-resolver-unittest.cc

use std::ptr;
use crate::lib::tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapInterpreterStateKey, MapMachineRepresentation, eq_map, eq_tree_const_iterator, ne};
use crate::lib::memory::{
    UniquePtrGapResolverTestAliasingTest, UniquePtrGapResolverTestComplexParallelMovesTest,
    UniquePtrGapResolverTestFuzzResolverTest, allocator, make_unique,
};
use crate::lib::set::SetInstructionOperandAllocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeInterpreterStateKey, TreeNodeMachineRepresentation};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, check_ge, check_lt, unreachable, v8_fatal};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_pointers, is_floating_point, is_simd128};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::AliasingKind;
use crate::src::compiler::backend::gap_resolver::{GapResolver, GapResolverAssembler};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, InstructionOperand, InstructionSequence, LocationKind, LocationOperand,
    MoveOperands, ParallelMove,
};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_interpreter_state;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static GET_REG_CONFIG: rt::Const<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Const::new(Some(RegisterConfiguration::default_plain));

/// Fragments the given FP operand into an equivalent set of FP operands to
/// simplify ParallelMove equivalence testing.
pub unsafe fn get_canonical_operands(
    op: Ptr<InstructionOperand>,
    fragments: Ptr<vector<InstructionOperand, allocator<InstructionOperand>>>,
) {
    let _cmp = matches!(FP_ALIASING, AliasingKind::Combine);
    rt::check!(_cmp, v8_fatal, c"kFPAliasing == AliasingKind::kCombine");
    check!(op.is_fp_location_operand(), c"op.IsFPLocationOperand()");
    let loc = LocationOperand::cast_instruction_operand(op);
    let rep = loc.representation();
    let mut base: i32 = -1;
    let aliases = (*rt::known(*GET_REG_CONFIG.p())()).get_aliases(rep, 0, MachineRepresentation::Float32, base.p());
    check_lt!(0, aliases, c"0 < aliases");
    check_ge!(4, aliases, c"4 >= aliases");
    let mut step: i32 = 1;
    let index: i32;
    if op.is_fp_register() {
        index = loc.register_code().wrapping_mul(aliases);
    } else {
        index = loc.index();
        step = -1;
    }
    for i in 0..aliases {
        fragments.push_back_move(
            AllocatedOperand::new(
                loc.location_kind(),
                MachineRepresentation::Float32,
                index.wrapping_add(i.wrapping_mul(step)),
            )
            .base
            .base,
        );
    }
}

/// Fake frame size. The test's stack operand indices should be below this value.
/// Stack slots above this value correspond to temporaries pushed by the gap
/// resolver to resolve move cycles, and are ignored when comparing interpreter
/// states.
pub const LAST_FRAME_SLOT_ID: i32 = 1000;

/// The state of our move interpreter is the mapping of operands to values. Note
/// that the actual values don't really matter, all we care about is equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterState {
    pub values: MapInterpreterStateKey,
    pub scratch: InterpreterStateKey,
}

impl InterpreterState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.values.construct();
        self.m().scratch = InterpreterStateKey {
            is_constant: false,
            rep: MachineRepresentation::None,
            kind: LocationKind::REGISTER,
            index: 0,
        };
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.values.construct_copy_map::<Ptr<pair<InterpreterStateKey, InterpreterStateKey>>>(other.values.p());
        self.m().scratch = other.scratch;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.values.destroy_5(); }
}

/// struct for mapping operands to a unique value, that makes it easier to
/// detect illegal parallel moves, and to evaluate moves for equivalence. This
/// is a one way transformation. All general register and slot operands are
/// mapped to the default representation. FP registers and slots are mapped to
/// float64 except on architectures with non-simple FP register aliasing, where
/// the actual representation is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterStateKey {
    pub is_constant: bool,
    pub rep: MachineRepresentation,
    pub kind: LocationKind,
    pub index: i32,
}

impl InterpreterStateKey {
    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool {
        if self.is_constant != other.is_constant {
            return self.is_constant;
        }
        if self.rep != other.rep {
            return (self.rep as u8) < other.rep as u8;
        }
        if self.kind != other.kind {
            return (self.kind as i32) < other.kind as i32;
        }
        self.index < other.index
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.is_constant == other.is_constant
            && self.rep == other.rep
            && self.kind == other.kind
            && self.index == other.index
    }
}

impl InterpreterState {
    #[inline]
    pub unsafe fn execute_in_parallel(&self, moves: Ptr<ParallelMove>) {
        rt::object!(copy = Self::construct_copy(self.p()));
        for m in rt::values(moves.begin(), moves.end()) {
            check!(!m.is_redundant(), c"!m->IsRedundant()");
            let src = m.source_mut();
            let dst = m.destination_mut();
            if matches!(FP_ALIASING, AliasingKind::Combine)
                && src.is_fp_location_operand()
                && dst.is_fp_location_operand()
            {
                // Canonicalize FP location-location moves by fragmenting them into
                // an equivalent sequence of float32 moves, to simplify state
                // equivalence testing.
                rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, src_fragments = vector::<InstructionOperand, allocator<InstructionOperand>>::new());
                get_canonical_operands(src, src_fragments.p());
                check!(!src_fragments.empty(), c"!src_fragments.empty()");
                rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, dst_fragments = vector::<InstructionOperand, allocator<InstructionOperand>>::new());
                get_canonical_operands(dst, dst_fragments.p());
                check_eq!(src_fragments.size(), dst_fragments.size(), c"src_fragments.size() == dst_fragments.size()");
                let mut i: usize = 0;
                while i < src_fragments.size() {
                    self.write(dst_fragments.index_mut(i), copy.read(src_fragments.index_mut(i)));
                    i += 1;
                }
                continue;
            }
            // All other moves.
            self.write(dst, copy.read(src));
        }
    }

    #[inline]
    pub unsafe fn execute_move(&self, zone: Ptr<Zone>, source: Ptr<InstructionOperand>, dest: Ptr<InstructionOperand>) {
        let moves = zone.make(ParallelMove::new(zone));
        moves.add_move(source, dest);
        self.execute_in_parallel(moves);
    }

    #[inline]
    pub unsafe fn move_to_temp_location(&self, source: Ptr<InstructionOperand>) {
        self.m().scratch = Self::key_for(source);
    }

    #[inline]
    pub unsafe fn move_from_temp_location(&self, dst: Ptr<InstructionOperand>) {
        let src = AllocatedOperand::new(self.scratch.kind, self.scratch.rep, self.scratch.index);
        if matches!(FP_ALIASING, AliasingKind::Combine) && src.is_fp_location_operand() && dst.is_fp_location_operand()
        {
            // Canonicalize FP location-location moves by fragmenting them into
            // an equivalent sequence of float32 moves, to simplify state
            // equivalence testing.
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, src_fragments = vector::<InstructionOperand, allocator<InstructionOperand>>::new());
            get_canonical_operands(src.base.base.p(), src_fragments.p());
            check!(!src_fragments.empty(), c"!src_fragments.empty()");
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, dst_fragments = vector::<InstructionOperand, allocator<InstructionOperand>>::new());
            get_canonical_operands(dst, dst_fragments.p());
            check_eq!(src_fragments.size(), dst_fragments.size(), c"src_fragments.size() == dst_fragments.size()");
            let mut i: usize = 0;
            while i < src_fragments.size() {
                self.write(dst_fragments.index_mut(i), Self::key_for(src_fragments.index_mut(i)));
                i += 1;
            }
            return;
        }
        self.write(dst, self.scratch);
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq_map(self.values.p(), other.values.p()) }

    /// Clear stack operands above LAST_FRAME_SLOT_ID. They correspond to temporaries
    /// pushed by the gap resolver to break cycles.
    #[inline]
    pub unsafe fn clear_temps(&self) {
        let mut it = self.values.begin_mut_2();
        while ne(it, self.values.end_mut_3()) {
            if matches!(it.arrow().first.kind, LocationKind::STACK_SLOT) && it.arrow().first.index >= LAST_FRAME_SLOT_ID
            {
                it = self.values.erase_tree_iterator_2(it);
            } else {
                it.post_inc(0);
            }
        }
    }

    #[inline]
    pub unsafe fn read(&self, op: Ptr<InstructionOperand>) -> InterpreterStateKey {
        let it = self.values.find_2(Ptr::to(&mut Self::key_for(op)));
        if eq_tree_const_iterator(it, self.values.end_4()) { Self::value_for(op) } else { it.arrow().second }
    }

    #[inline]
    pub unsafe fn write(&self, dst: Ptr<InstructionOperand>, v: InterpreterStateKey) {
        if v.eq(Self::value_for(dst)) {
            self.values.erase_value::<TreeNodeInterpreterStateKey, allocator<TreeNodeInterpreterStateKey>>(Ptr::to(
                &mut Self::key_for(dst),
            ));
        } else {
            *self.values.index_4(Ptr::to(&mut Self::key_for(dst))).m() = v;
        }
    }

    #[inline]
    pub unsafe fn key_for(op: Ptr<InstructionOperand>) -> InterpreterStateKey {
        let is_constant = op.is_constant();
        let mut rep = InstructionSequence::default_representation();
        let mut kind = LocationKind::REGISTER;
        let index: i32;
        if !is_constant {
            let loc_op = LocationOperand::cast_instruction_operand(op);
            // Preserve FP representation when FP register aliasing is complex.
            // Otherwise, canonicalize to Float64.
            if is_floating_point(loc_op.representation()) {
                if matches!(FP_ALIASING, AliasingKind::Independent) {
                    rep = if is_simd128(loc_op.representation()) {
                        MachineRepresentation::Simd128
                    } else {
                        MachineRepresentation::Float64
                    };
                } else if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    rep = MachineRepresentation::Float64;
                } else {
                    rep = loc_op.representation();
                }
            }
            if loc_op.is_any_register() {
                index = loc_op.register_code();
            } else {
                index = loc_op.index();
            }
            kind = loc_op.location_kind();
        } else {
            index = ConstantOperand::cast_instruction_operand(op).virtual_register();
            kind = LocationKind::REGISTER;
        }
        let key = InterpreterStateKey { is_constant, rep, kind, index };
        key
    }

    #[inline]
    pub unsafe fn value_for(op: Ptr<InstructionOperand>) -> InterpreterStateKey { Self::key_for(op) }
}

impl rt::Destroy for InterpreterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterState) { InterpreterState::destroy(&*this) }
}

/// An abstract interpreter for moves, swaps and parallel moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveInterpreter {
    pub base: GapResolverAssembler,
    pub zone: Ptr<Zone>,
    pub state: InterpreterState,
    pub sp_delta: i32,
    pub pending_scratch_use: bool,
}

rt::derives!(MoveInterpreter, base: GapResolverAssembler);

impl MoveInterpreter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOVE_INTERPRETER_VTABLE));
        self.state.destroy();
        GapResolverAssembler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        *self.p().cast::<GapResolverAssembler>().m() = GapResolverAssembler::new();
        self.m().vptr = Ptr::new(rt::table!(MOVE_INTERPRETER_VTABLE));
        self.m().zone = zone;
        self.state.construct();
        self.m().sp_delta = 0;
        self.m().pending_scratch_use = false;
    }

    #[inline]
    pub unsafe fn push(&self, source: Ptr<InstructionOperand>) -> AllocatedOperand {
        let rep = LocationOperand::cast_mut(source).representation();
        let new_slots = element_size_in_pointers(rep);
        let mut stack_slot = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            rep,
            LAST_FRAME_SLOT_ID.wrapping_add(self.sp_delta).wrapping_add(new_slots),
        );
        let moves = self.zone.make(ParallelMove::new(self.zone));
        moves.add_move(source, stack_slot.base.base.p());
        self.state.execute_move(self.zone, source, stack_slot.base.base.p());
        self.m().sp_delta = self.sp_delta.wrapping_add(new_slots);
        self.m().temp_slots = self.temp_slots.wrapping_add(new_slots);
        stack_slot
    }

    #[inline]
    pub unsafe fn pop(&self, dest: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        let dropped_slots = element_size_in_pointers(rep);
        let temp_slot = LAST_FRAME_SLOT_ID.wrapping_add(self.sp_delta);
        let mut stack_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, rep, temp_slot);
        self.state.execute_move(self.zone, stack_slot.base.base.p(), dest);
        self.m().sp_delta = self.sp_delta.wrapping_sub(dropped_slots);
        self.m().temp_slots = self.temp_slots.wrapping_sub(dropped_slots);
        check_ge!(self.temp_slots, 0, c"temp_slots_ >= 0");
    }

    #[inline]
    pub unsafe fn pop_temp_stack_slots(&self) {
        if self.temp_slots > 0 {
            self.m().sp_delta = self.sp_delta.wrapping_sub(self.temp_slots);
            self.m().temp_slots = 0;
        }
        check_eq!(self.sp_delta, 0, c"sp_delta_ == 0");
        self.state.clear_temps();
    }

    #[inline]
    pub unsafe fn move_to_temp_location(&self, source: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        if self.pending_scratch_use {
            self.push(source);
        } else {
            self.state.move_to_temp_location(source);
        }
    }

    #[inline]
    pub unsafe fn move_temp_location_to(&self, dest: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        if self.pending_scratch_use {
            self.pop(dest, rep);
            self.m().pending_scratch_use = false;
        } else {
            self.state.move_from_temp_location(dest);
        }
    }

    #[inline]
    pub unsafe fn set_pending_move(&self, move_: Ptr<MoveOperands>) {
        if move_.source_mut().is_any_stack_slot() && move_.destination_mut().is_any_stack_slot() {
            self.m().pending_scratch_use = true;
        }
    }

    #[inline]
    pub unsafe fn assemble_move(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        let moves = self.zone.make(ParallelMove::new(self.zone));
        moves.add_move(source, destination);
        self.state.execute_in_parallel(moves);
    }

    #[inline]
    pub unsafe fn assemble_swap(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        check_eq!(
            LocationOperand::cast_mut(source).representation(),
            LocationOperand::cast_mut(destination).representation(),
            c"LocationOperand::cast(source)->representation() == LocationOperand::cast(destination)->representation()"
        );
        let moves = self.zone.make(ParallelMove::new(self.zone));
        moves.add_move(source, destination);
        moves.add_move(destination, source);
        self.state.execute_in_parallel(moves);
    }

    #[inline]
    pub unsafe fn assemble_parallel_move(&self, moves: Ptr<ParallelMove>) { self.state.execute_in_parallel(moves); }

    #[inline]
    pub unsafe fn state(&self, ret: Ptr<InterpreterState>) { ret.construct_copy(self.state.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveInterpreterVtable {
    pub destroy: unsafe fn(*mut MoveInterpreter),
    pub delete: unsafe fn(*mut MoveInterpreter),
    pub assemble_move: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, *mut InstructionOperand),
    pub assemble_swap: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, *mut InstructionOperand),
    pub push: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand) -> AllocatedOperand,
    pub pop: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, u8),
    pub pop_temp_stack_slots: unsafe fn(*mut MoveInterpreter),
    pub move_to_temp_location: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, u8),
    pub move_temp_location_to: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, u8),
    pub set_pending_move: unsafe fn(*mut MoveInterpreter, *mut MoveOperands),
}

impl rt::Destroy for MoveInterpreter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveInterpreter) { MoveInterpreter::destroy(&*this) }
}

pub static MOVE_INTERPRETER_VTABLE: rt::Const<(rt::VTable<MoveInterpreterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveInterpreterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assemble_move: |p0, p1, p2| unsafe { (*p0).assemble_move(Ptr::new(p1), Ptr::new(p2)) },
        assemble_swap: |p0, p1, p2| unsafe { (*p0).assemble_swap(Ptr::new(p1), Ptr::new(p2)) },
        push: |p0, p1| unsafe { (*p0).push(Ptr::new(p1)) },
        pop: |p0, p1, p2| unsafe { (*p0).pop(Ptr::new(p1), MachineRepresentation::from_raw(p2)) },
        pop_temp_stack_slots: |p0| unsafe { (*p0).pop_temp_stack_slots() },
        move_to_temp_location: |p0, p1, p2| unsafe {
            (*p0).move_to_temp_location(Ptr::new(p1), MachineRepresentation::from_raw(p2))
        },
        move_temp_location_to: |p0, p1, p2| unsafe {
            (*p0).move_temp_location_to(Ptr::new(p1), MachineRepresentation::from_raw(p2))
        },
        set_pending_move: |p0, p1| unsafe { (*p0).set_pending_move(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMoveCreator {
    /// min(num_alloctable_general_registers for each arch) == 5 from
    /// assembler-ia32.h
    pub max_index: i32,
    pub max_indices: i32,
    pub zone: Ptr<Zone>,
    pub rng: Ptr<RandomNumberGenerator>,
}

impl ParallelMoveCreator {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, rng: Ptr<RandomNumberGenerator>) -> Self {
        let mut this = Self { max_index: 5, max_indices: 0, zone, rng };
        this.max_indices = this.max_index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.zone }

    /// Creates a ParallelMove with 'size' random MoveOperands. Note that illegal
    /// moves will be rejected, so the actual number of MoveOperands may be less.
    #[inline]
    pub unsafe fn create(&self, size: i32) -> Ptr<ParallelMove> {
        let parallel_move = self.main_zone().make(ParallelMove::new(self.main_zone()));
        // Valid ParallelMoves can't have interfering destination ops.
        rt::object!(destinations = SetInstructionOperandAllocator::construct());
        // Valid ParallelMoves can't have interfering source ops of different reps.
        rt::object!(sources = MapMachineRepresentation::construct());
        for _ in 0..size {
            let rep = self.random_representation();
            let mo = MoveOperands::new(self.create_random_operand(true, rep), self.create_random_operand(false, rep));
            if mo.is_redundant() {
                continue;
            }
            let dst = mo.destination_mut();
            let mut reject = false;
            // On architectures where FP register aliasing is non-simple, update the
            // destinations set with the float equivalents of the operand and check
            // that all destinations are unique and do not alias each other.
            if matches!(FP_ALIASING, AliasingKind::Combine) && mo.destination_mut().is_fp_location_operand() {
                rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, dst_fragments = vector::<InstructionOperand, allocator<InstructionOperand>>::new());
                get_canonical_operands(dst, dst_fragments.p());
                check!(!dst_fragments.empty(), c"!dst_fragments.empty()");
                let mut j: usize = 0;
                while j < dst_fragments.size() {
                    if tree::eq_tree_const_iterator(
                        destinations.find_mut(dst_fragments.index_mut(j)),
                        destinations.end_mut(),
                    ) {
                        destinations.insert_copy_2(dst_fragments.index_mut(j));
                    } else {
                        reject = true;
                        break;
                    }
                    j += 1;
                }
                // Update the sources map, and check that no FP source has multiple
                // representations.
                let src = mo.source_mut();
                if src.is_fp_register() {
                    rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, src_fragments = vector::<InstructionOperand, allocator<InstructionOperand>>::new());
                    let src_rep = LocationOperand::cast_instruction_operand(src).representation();
                    get_canonical_operands(src, src_fragments.p());
                    check!(!src_fragments.empty(), c"!src_fragments.empty()");
                    let mut j: usize = 0;
                    while j < src_fragments.size() {
                        let find_it = sources.find_mut(src_fragments.index_mut(j));
                        if ne(find_it, sources.end_mut()) && find_it.arrow().second != src_rep {
                            reject = true;
                            break;
                        }
                        sources.insert_pair_pair::<TreeNodeMachineRepresentation, allocator<TreeNodeMachineRepresentation>>(Ptr::to(&mut make_pair::<Ptr<InstructionOperand>, Ptr<MachineRepresentation>, _, _, InstructionOperand, MachineRepresentation>(*src_fragments.index_mut(j), src_rep)));
                        j += 1;
                    }
                }
            } else if tree::eq_tree_const_iterator(destinations.find_mut(dst), destinations.end_mut()) {
                destinations.insert_copy_2(dst);
            } else {
                reject = true;
            }
            if !reject {
                parallel_move.add_move(mo.source_mut(), mo.destination_mut());
            }
        }
        parallel_move
    }

    /// Creates a ParallelMove from a list of operand pairs. Even operands are
    /// destinations, odd ones are sources.
    #[inline]
    pub unsafe fn create_instruction_operand(
        &self,
        operand_pairs: Ptr<vector<InstructionOperand, allocator<InstructionOperand>>>,
    ) -> Ptr<ParallelMove> {
        let parallel_move = self.main_zone().make(ParallelMove::new(self.main_zone()));
        let mut i: usize = 0;
        while i < operand_pairs.size() {
            let dst = operand_pairs.index(i);
            let src = operand_pairs.index(i + 1);
            parallel_move.add_move(src, dst);
            i = i.wrapping_add(2);
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn random_representation(&self) -> MachineRepresentation {
        let index = self.rng.next_int_with_max(6);
        match index {
            0 => return MachineRepresentation::Word32,
            1 => return MachineRepresentation::Word64,
            2 => return MachineRepresentation::Float32,
            3 => return MachineRepresentation::Float64,
            4 => return MachineRepresentation::Simd128,
            5 => return MachineRepresentation::Tagged,
            _ => {}
        }
        unreachable!()
    }

    /// Non-FP slots shouldn't overlap FP slots.
    /// FP slots with different representations shouldn't overlap.
    #[inline]
    pub unsafe fn get_valid_slot_index(&self, rep: MachineRepresentation, index: i32) -> i32 {
        rt::dcheck!(self.max_index >= index);
        // The first group of slots are for non-FP values.
        if !is_floating_point(rep) {
            return index;
        }
        // The next group are for float values.
        let mut base = self.max_indices;
        if matches!(rep, MachineRepresentation::Float32) {
            return base.wrapping_add(index);
        }
        // Double values.
        base = base.wrapping_add(self.max_indices);
        if matches!(rep, MachineRepresentation::Float64) {
            return base.wrapping_add(index.wrapping_mul(2));
        }
        // SIMD values
        base = base.wrapping_add(self.max_indices.wrapping_mul(2));
        let _cmp = matches!(rep, MachineRepresentation::Simd128);
        rt::check!(_cmp, v8_fatal, c"MachineRepresentation::kSimd128 == rep");
        base.wrapping_add(index.wrapping_mul(4))
    }

    #[inline]
    pub unsafe fn create_random_operand(&self, is_source: bool, rep: MachineRepresentation) -> InstructionOperand {
        let conf = RegisterConfiguration::default();
        let get_valid_register_code = move |rep: MachineRepresentation, index: i32| match rep {
            MachineRepresentation::Float32 => conf.get_allocatable_float_code(index),
            MachineRepresentation::Float64 => conf.get_allocatable_double_code(index),
            MachineRepresentation::Simd128 => conf.get_allocatable_simd128_code(index),
            _ => conf.get_allocatable_general_code(index),
        };
        let index = self.rng.next_int_with_max(self.max_index);
        // destination can't be Constant.
        match self.rng.next_int_with_max(if is_source { 3 } else { 2 }) {
            0 => {
                return AllocatedOperand::new(LocationKind::STACK_SLOT, rep, self.get_valid_slot_index(rep, index))
                    .base
                    .base;
            }
            1 => {
                return AllocatedOperand::new(LocationKind::REGISTER, rep, get_valid_register_code(rep, index))
                    .base
                    .base;
            }
            2 => return ConstantOperand::new(index).base,
            _ => {}
        }
        unreachable!()
    }
}

pub unsafe fn run_test(pm: Ptr<ParallelMove>, zone: Ptr<Zone>) {
    // Note: The gap resolver modifies the ParallelMove, so interpret first.
    rt::object!(mi1 = MoveInterpreter::construct(zone));
    mi1.assemble_parallel_move(pm);
    rt::object!(mi2 = MoveInterpreter::construct(zone));
    let resolver = GapResolver::new(mi2.cast());
    resolver.resolve(pm);
    rt::object!(InterpreterState, mut mi2_state = mi2.state());
    let _cmp: bool = {
        rt::object!(InterpreterState, t = mi1.state());
        cmp_eq_impl_interpreter_state(t, mi2_state.p())
    };
    rt::check!(_cmp, v8_fatal, c"mi1.state() == mi2_state");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestAliasingTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(GapResolverTestAliasingTest, base: TestWithIsolateAndZone);

impl GapResolverTestAliasingTest {
    pub unsafe fn test_body(&self) {
        // On platforms with simple aliasing, these parallel moves are ill-formed.
        if !matches!(FP_ALIASING, AliasingKind::Combine) {
            return;
        }
        let pmc = ParallelMoveCreator::new(self.zone(), InternalTestWithIsolate::random_number_generator(self));
        let s0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 0);
        let s1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 1);
        let s2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 2);
        let s3 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 3);
        let s4 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 4);
        let d0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 0);
        let d1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 1);
        let d16 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 16);
        // Double slots must be odd to match frame allocation.
        let d_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Float64, 3);
        // Cycles involving s- and d-registers.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s2.base.base, /* s2 <- s0 */ s0.base.base, d0.base.base, /* d0 <- d1 */ d1.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d0.base.base, /* d0 <- d1 */ d1.base.base, s2.base.base, /* s2 <- s0 */ s0.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s2.base.base, /* s2 <- s1 */ s1.base.base, d0.base.base, /* d0 <- d1 */ d1.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d0.base.base, /* d0 <- d1 */ d1.base.base, s2.base.base, /* s2 <- s1 */ s1.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // Two cycles involving a single d-register.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d0.base.base, /* d0 <- d1 */ d1.base.base, s2.base.base, /* s2 <- s1 */ s1.base.base, s3.base.base, /* s3 <- s0 */ s0.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // Cycle with a float move that must be deferred until after swaps.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d0.base.base, /* d0 <- d1 */ d1.base.base, s2.base.base, /* s2 <- s0 */ s0.base.base, s3.base.base, /* s3 <- s4  must be deferred */ s4.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // Cycles involving s-registers and a non-aliased d-register.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d16.base.base, /* d16 <- d0 */ d0.base.base, s1.base.base, /* s1 <- s2 */ s2.base.base, d1.base.base, /* d1 <- d16 */ d16.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s2.base.base, /* s1 <- s2 */ s1.base.base, d0.base.base, /* d16 <- d0 */ d16.base.base, d16.base.base, /* d1 <- d16 */ d1.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d0.base.base, /* d0 <- d16 */ d16.base.base, d16.base.base, /* s2 <- s0 */ d1.base.base, s3.base.base, /* d0 <- d1 */ s0.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // Cycle involving aliasing registers and a slot.
        rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[d_slot.base.base, /* dSlot <- d0 */ d0.base.base, d1.base.base, /* d1 <- dSlot */ d_slot.base.base, s0.base.base, /* s0 <- s3 */ s3.base.base])));
        run_test(pmc.create_instruction_operand(moves.p()), self.zone());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GapResolverTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Aliasing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    517,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(),
                517,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(),
                517,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGapResolverTestAliasingTest>(
                    TestFactoryImpl::<GapResolverTestAliasingTest>::new_gap_resolver_test_aliasing_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GapResolverTestAliasingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GAP_RESOLVER_TEST_ALIASING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestAliasingTestVtable {
    pub destroy: unsafe fn(*mut GapResolverTestAliasingTest),
    pub delete: unsafe fn(*mut GapResolverTestAliasingTest),
    pub set_up: unsafe fn(*mut GapResolverTestAliasingTest),
    pub tear_down: unsafe fn(*mut GapResolverTestAliasingTest),
    pub test_body: unsafe fn(*mut GapResolverTestAliasingTest),
    pub setup: unsafe fn(*mut GapResolverTestAliasingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GAP_RESOLVER_TEST_ALIASING_TEST_VTABLE: rt::Const<(rt::VTable<GapResolverTestAliasingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GapResolverTestAliasingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Test parallel moves that change the frame layout. These typically happen when
/// preparing tail-calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestComplexParallelMovesTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(GapResolverTestComplexParallelMovesTest, base: TestWithIsolateAndZone);

impl GapResolverTestComplexParallelMovesTest {
    pub unsafe fn test_body(&self) {
        let pmc = ParallelMoveCreator::new(self.zone(), InternalTestWithIsolate::random_number_generator(self));
        let w64_2 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, 2);
        let w64_5 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, 5);
        let s128_1 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 1);
        let s128_4 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 4);
        let s128_5 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 5);
        let s128_2 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 2);
        let w64_3 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, 3);
        let w64_0 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, 0);
        let s128_6 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 6);
        let w64_6 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word64, 6);
        let s128_reg = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Simd128, 0);
        {
            // A parallel move with multiple cycles that requires > 1 temporary
            // location.
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[w64_2.base.base, /* - */ w64_5.base.base, s128_1.base.base, /* - */ s128_4.base.base, s128_5.base.base, /* - */ s128_2.base.base, w64_3.base.base, /* - */ w64_0.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // Regression test for https://crbug.com/1335537.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s128_5.base.base, /* - */ s128_6.base.base, s128_1.base.base, /* - */ s128_6.base.base, w64_6.base.base, /* - */ w64_0.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // A cycle with 2 moves that should not use a swap, because the
        // interfering operands don't have the same base address.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s128_1.base.base, /* - */ s128_reg.base.base, s128_reg.base.base, /* - */ s128_2.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        // Another cycle with 2 moves that should not use a swap, because the
        // interfering operands don't have the same representation.
        {
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s128_2.base.base, /* - */ s128_5.base.base, w64_2.base.base, /* - */ w64_5.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
        if matches!(FP_ALIASING, AliasingKind::Overlap) {
            let f32_reg0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 0);
            let s128_reg1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Simd128, 1);
            let f32_reg1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 1);
            // Cycle with a stack-to-stack move and a narrower-to-wider FP move.
            {
                rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s128_reg.base.base, /* - */ s128_1.base.base, s128_1.base.base, /* - */ s128_5.base.base, s128_5.base.base, /* - */ s128_reg1.base.base, s128_reg1.base.base, /* - */ f32_reg0.base.base])));
                run_test(pmc.create_instruction_operand(moves.p()), self.zone());
            }
            // Cycle with a stack-to-stack move and a wider-to-narrower FP move.
            {
                rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s128_reg.base.base, /* - */ s128_1.base.base, s128_1.base.base, /* - */ s128_5.base.base, s128_5.base.base, /* - */ f32_reg1.base.base, f32_reg1.base.base, /* - */ s128_reg.base.base])));
                run_test(pmc.create_instruction_operand(moves.p()), self.zone());
            }
            // A 2-move cycle between mixed-width FP operands must not use assemble_swap.
            let f64_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Float64, 1);
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s128_reg.base.base, /* - */ f64_slot.base.base, f64_slot.base.base, /* - */ s128_reg.base.base])));
            run_test(pmc.create_instruction_operand(moves.p()), self.zone());
        }
    }
}

pub static GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gap_resolver_test_complex_parallel_moves_test_test_info() {
    *GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GapResolverTest".p(), rt::zeroed!(allocator<i8>))).0), c"ComplexParallelMoves".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 630)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(), 630), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(), 630), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGapResolverTestComplexParallelMovesTest>(TestFactoryImpl::<GapResolverTestComplexParallelMovesTest>::new_gap_resolver_test_complex_parallel_moves_test())).0).release().cast())
    };
}

impl GapResolverTestComplexParallelMovesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_VTABLE));
        // Test parallel moves that change the frame layout. These typically happen when
        // preparing tail-calls.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestComplexParallelMovesTestVtable {
    pub destroy: unsafe fn(*mut GapResolverTestComplexParallelMovesTest),
    pub delete: unsafe fn(*mut GapResolverTestComplexParallelMovesTest),
    pub set_up: unsafe fn(*mut GapResolverTestComplexParallelMovesTest),
    pub tear_down: unsafe fn(*mut GapResolverTestComplexParallelMovesTest),
    pub test_body: unsafe fn(*mut GapResolverTestComplexParallelMovesTest),
    pub setup: unsafe fn(*mut GapResolverTestComplexParallelMovesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_VTABLE: rt::Const<(
    rt::VTable<GapResolverTestComplexParallelMovesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GapResolverTestComplexParallelMovesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestFuzzResolverTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(GapResolverTestFuzzResolverTest, base: TestWithIsolateAndZone);

impl GapResolverTestFuzzResolverTest {
    pub unsafe fn test_body(&self) {
        let pmc = ParallelMoveCreator::new(self.zone(), InternalTestWithIsolate::random_number_generator(self));
        for size in 0..80i32 {
            for _ in 0..50i32 {
                run_test(pmc.create(size), self.zone());
            }
        }
    }
}

pub static GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gap_resolver_test_fuzz_resolver_test_test_info() {
    *GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GapResolverTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FuzzResolver".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    734,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(),
                734,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".p(),
                734,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGapResolverTestFuzzResolverTest>(
                    TestFactoryImpl::<GapResolverTestFuzzResolverTest>::new_gap_resolver_test_fuzz_resolver_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GapResolverTestFuzzResolverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestFuzzResolverTestVtable {
    pub destroy: unsafe fn(*mut GapResolverTestFuzzResolverTest),
    pub delete: unsafe fn(*mut GapResolverTestFuzzResolverTest),
    pub set_up: unsafe fn(*mut GapResolverTestFuzzResolverTest),
    pub tear_down: unsafe fn(*mut GapResolverTestFuzzResolverTest),
    pub test_body: unsafe fn(*mut GapResolverTestFuzzResolverTest),
    pub setup: unsafe fn(*mut GapResolverTestFuzzResolverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_VTABLE: rt::Const<
    (rt::VTable<GapResolverTestFuzzResolverTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GapResolverTestFuzzResolverTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
