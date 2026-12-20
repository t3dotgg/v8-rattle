// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/gap-resolver-unittest.cc

use crate::include::v8_maybe::Eq;
use crate::lib::tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    LazySynthThreeWayComparatorMachineRepresentation, MapInterpreterStateKey, MapMachineRepresentation,
    __map_const_iterator, __map_iterator, eq_tree_const_iterator, ne,
};
use crate::lib::memory::{
    UniquePtrGapResolverTestAliasingTest, UniquePtrGapResolverTestComplexParallelMovesTest,
    UniquePtrGapResolverTestFuzzResolverTest, allocator, make_unique,
};
use crate::lib::set::SetInstructionOperandAllocator;
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorInterpreterStateKey, TreeIteratorInterpreterStateKey, TreeIteratorMachineRepresentation,
    TreeNodeInterpreterStateKey, TreeNodeMachineRepresentation, __tree_node,
};
use crate::lib::utility::{__lazy_synth_three_way_comparator, make_pair};
use crate::lib::vector::VectorInstructionOperand;
use crate::src::base::logging::{check, check_eq, check_eq_3, check_ge, check_lt, cmp_eq_impl_8, unreachable, v8_fatal};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_pointers, is_floating_point, is_simd128};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::AliasingKind;
use crate::src::compiler::backend::gap_resolver::{GapResolver, GapResolverAssembler};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, CompareOperandModuloType, ConstantOperand, InstructionOperand, InstructionSequence, LocationKind,
    LocationOperand, MoveOperands, ParallelMove,
};
use crate::src::copies::base::logging::cmp_eq_impl_machine_representation;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::map::eq;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_aliasing_kind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static GET_REG_CONFIG: rt::Const<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Const::new(Some(RegisterConfiguration::default));

/// Fragments the given FP operand into an equivalent set of FP operands to
/// simplify ParallelMove equivalence testing.
pub unsafe fn get_canonical_operands(op: *const InstructionOperand, fragments: *mut VectorInstructionOperand) {
    let _cmp = cmp_eq_impl_aliasing_kind(FP_ALIASING, AliasingKind::Combine);
    rt::check!(_cmp, v8_fatal, c"kFPAliasing == AliasingKind::kCombine");
    check!(InstructionOperand::is_fp_location_operand(op), c"op.IsFPLocationOperand()");
    let loc = LocationOperand::cast_instruction_operand(op);
    let rep = loc.representation();
    let mut base: i32 = -1;
    let aliases = RegisterConfiguration::get_aliases(
        rt::known(*GET_REG_CONFIG.p())(),
        rep,
        0,
        MachineRepresentation::Float32,
        &raw mut base,
    );
    check_lt!(0, aliases, c"0 < aliases");
    check_ge!(4, aliases, c"4 >= aliases");
    let mut step: i32 = 1;
    let index: i32;
    if InstructionOperand::is_fp_register(op) {
        index = loc.register_code().wrapping_mul(aliases);
    } else {
        index = loc.index();
        step = -1;
    }
    for i in 0..aliases {
        VectorInstructionOperand::push_back_move_move(
            fragments,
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
    pub unsafe fn construct(this: *mut Self) {
        MapInterpreterStateKey::construct(&raw mut (*this).values);
        (*this).scratch = InterpreterStateKey {
            is_constant: false,
            rep: MachineRepresentation::None,
            kind: LocationKind::REGISTER,
            index: 0,
        };
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        MapInterpreterStateKey::construct_copy_map(&raw mut (*this).values, &raw const (*p1).values);
        (*this).scratch = (*p1).scratch;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapInterpreterStateKey::destroy::<TreeNodeInterpreterStateKey, ()>(&raw mut (*this).values);
    }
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
    pub unsafe fn execute_in_parallel(this: *mut Self, moves: *const ParallelMove) {
        rt::object!(copy = Self::construct_copy(this));
        for m in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
        ) {
            check!(!MoveOperands::is_redundant(m), c"!m->IsRedundant()");
            let src = MoveOperands::source_mut(m) as *const InstructionOperand;
            let dst = MoveOperands::destination_mut(m) as *const InstructionOperand;
            if matches!(FP_ALIASING, AliasingKind::Combine)
                && InstructionOperand::is_fp_location_operand(src)
                && InstructionOperand::is_fp_location_operand(dst)
            {
                // Canonicalize FP location-location moves by fragmenting them into
                // an equivalent sequence of float32 moves, to simplify state
                // equivalence testing.
                rt::scoped!(VectorInstructionOperand, src_fragments = VectorInstructionOperand::new());
                get_canonical_operands(src, &raw mut src_fragments);
                check!(!VectorInstructionOperand::empty(&raw const src_fragments), c"!src_fragments.empty()");
                rt::scoped!(VectorInstructionOperand, dst_fragments = VectorInstructionOperand::new());
                get_canonical_operands(dst, &raw mut dst_fragments);
                check_eq_3!(
                    VectorInstructionOperand::size(&raw const src_fragments),
                    VectorInstructionOperand::size(&raw const dst_fragments),
                    c"src_fragments.size() == dst_fragments.size()"
                );
                let mut i: usize = 0;
                while i < VectorInstructionOperand::size(&raw const src_fragments) {
                    Self::write(
                        this,
                        VectorInstructionOperand::index(&raw mut dst_fragments, i),
                        Self::read(copy, VectorInstructionOperand::index(&raw mut src_fragments, i)),
                    );
                    i += 1;
                }
                continue;
            }
            // All other moves.
            Self::write(this, dst, Self::read(copy, src));
        }
    }

    #[inline]
    pub unsafe fn execute_move(
        this: *mut Self,
        zone: *mut Zone,
        source: *mut InstructionOperand,
        dest: *mut InstructionOperand,
    ) {
        let moves = Zone::make::<ParallelMove>(zone, ParallelMove::new(zone));
        ParallelMove::add_move(moves, source, dest);
        Self::execute_in_parallel(this, moves);
    }

    #[inline]
    pub unsafe fn move_to_temp_location(this: *mut Self, source: *mut InstructionOperand) {
        (*this).scratch = Self::key_for(source);
    }

    #[inline]
    pub unsafe fn move_from_temp_location(this: *mut Self, dst: *mut InstructionOperand) {
        let src = AllocatedOperand::new((*this).scratch.kind, (*this).scratch.rep, (*this).scratch.index);
        if matches!(FP_ALIASING, AliasingKind::Combine)
            && InstructionOperand::is_fp_location_operand(&raw const src.base.base)
            && InstructionOperand::is_fp_location_operand(dst)
        {
            // Canonicalize FP location-location moves by fragmenting them into
            // an equivalent sequence of float32 moves, to simplify state
            // equivalence testing.
            rt::scoped!(VectorInstructionOperand, src_fragments = VectorInstructionOperand::new());
            get_canonical_operands(&raw const src.base.base, &raw mut src_fragments);
            check!(!VectorInstructionOperand::empty(&raw const src_fragments), c"!src_fragments.empty()");
            rt::scoped!(VectorInstructionOperand, dst_fragments = VectorInstructionOperand::new());
            get_canonical_operands(dst, &raw mut dst_fragments);
            check_eq_3!(
                VectorInstructionOperand::size(&raw const src_fragments),
                VectorInstructionOperand::size(&raw const dst_fragments),
                c"src_fragments.size() == dst_fragments.size()"
            );
            let mut i: usize = 0;
            while i < VectorInstructionOperand::size(&raw const src_fragments) {
                Self::write(
                    this,
                    VectorInstructionOperand::index(&raw mut dst_fragments, i),
                    Self::key_for(VectorInstructionOperand::index(&raw mut src_fragments, i)),
                );
                i += 1;
            }
            return;
        }
        Self::write(this, dst, (*this).scratch);
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(&raw const (*this).values, &raw const (*other).values)
    }

    /// Clear stack operands above LAST_FRAME_SLOT_ID. They correspond to temporaries
    /// pushed by the gap resolver to break cycles.
    #[inline]
    pub unsafe fn clear_temps(this: *mut Self) {
        let mut it = MapInterpreterStateKey::begin_2(&raw mut (*this).values);
        while ne::<InterpreterStateKey, InterpreterStateKey, TreeNodeInterpreterStateKey>(
            it,
            MapInterpreterStateKey::end_2(&raw mut (*this).values),
        ) {
            if matches!(
                (*__map_iterator::<TreeIteratorInterpreterStateKey>::arrow(&raw const it)).first.kind,
                LocationKind::STACK_SLOT
            ) && (*__map_iterator::<TreeIteratorInterpreterStateKey>::arrow(&raw const it)).first.index
                >= LAST_FRAME_SLOT_ID
            {
                it = MapInterpreterStateKey::erase_tree_iterator::<TreeNodeInterpreterStateKey>(
                    &raw mut (*this).values,
                    it,
                );
            } else {
                __map_iterator::<TreeIteratorInterpreterStateKey>::post_inc(&raw mut it, 0);
            }
        }
    }

    #[inline]
    pub unsafe fn read(this: *const Self, op: *const InstructionOperand) -> InterpreterStateKey {
        let it = MapInterpreterStateKey::find_const_2(&raw const (*this).values, &Self::key_for(op));
        if eq_tree_const_iterator::<InterpreterStateKey, InterpreterStateKey, TreeNodeInterpreterStateKey>(
            it,
            MapInterpreterStateKey::end_const_2(&raw const (*this).values),
        ) {
            Self::value_for(op)
        } else {
            (*__map_const_iterator::<TreeConstIteratorInterpreterStateKey>::arrow(&raw const it)).second
        }
    }

    #[inline]
    pub unsafe fn write(this: *mut Self, dst: *const InstructionOperand, v: InterpreterStateKey) {
        if v.eq(Self::value_for(dst)) {
            MapInterpreterStateKey::erase_k_3(&raw mut (*this).values, &Self::key_for(dst));
        } else {
            *MapInterpreterStateKey::index_move_3(&raw mut (*this).values, &mut Self::key_for(dst)) = v;
        }
    }

    #[inline]
    pub unsafe fn key_for(op: *const InstructionOperand) -> InterpreterStateKey {
        let is_constant = (*op).is_constant();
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
            if InstructionOperand::is_any_register(&raw const loc_op.base) {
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
    pub unsafe fn value_for(op: *const InstructionOperand) -> InterpreterStateKey { Self::key_for(op) }
}

impl rt::Destroy for InterpreterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterState) { InterpreterState::destroy(this) }
}

impl Eq<*const InterpreterState> for InterpreterState {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { InterpreterState::eq(this, other) }
}

/// An abstract interpreter for moves, swaps and parallel moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveInterpreter {
    pub base: GapResolverAssembler,
    pub zone: *mut Zone,
    pub state: InterpreterState,
    pub sp_delta: i32,
    pub pending_scratch_use: bool,
}

impl MoveInterpreter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOVE_INTERPRETER_VTABLE.0.0.slots as *const rt::Table;
        InterpreterState::destroy(&raw mut (*this).state);
        GapResolverAssembler::destroy(this as *mut GapResolverAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        *(this as *mut GapResolverAssembler) = GapResolverAssembler::new();
        (*this).base.vptr = &raw const MOVE_INTERPRETER_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone = zone;
        InterpreterState::construct(&raw mut (*this).state);
        (*this).sp_delta = 0;
        (*this).pending_scratch_use = false;
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, source: *mut InstructionOperand) -> AllocatedOperand {
        let rep = (*LocationOperand::cast(source)).representation();
        let new_slots = element_size_in_pointers(rep);
        let mut stack_slot = AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            rep,
            LAST_FRAME_SLOT_ID.wrapping_add((*this).sp_delta).wrapping_add(new_slots),
        );
        let moves = Zone::make::<ParallelMove>((*this).zone, ParallelMove::new((*this).zone));
        ParallelMove::add_move(moves, source, &raw const stack_slot.base.base);
        InterpreterState::execute_move(&raw mut (*this).state, (*this).zone, source, &raw mut stack_slot.base.base);
        (*this).sp_delta = (*this).sp_delta.wrapping_add(new_slots);
        (*this).base.temp_slots = (*this).base.temp_slots.wrapping_add(new_slots);
        stack_slot
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self, dest: *mut InstructionOperand, rep: MachineRepresentation) {
        let dropped_slots = element_size_in_pointers(rep);
        let temp_slot = LAST_FRAME_SLOT_ID.wrapping_add((*this).sp_delta);
        let mut stack_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, rep, temp_slot);
        InterpreterState::execute_move(&raw mut (*this).state, (*this).zone, &raw mut stack_slot.base.base, dest);
        (*this).sp_delta = (*this).sp_delta.wrapping_sub(dropped_slots);
        (*this).base.temp_slots = (*this).base.temp_slots.wrapping_sub(dropped_slots);
        check_ge!((*this).base.temp_slots, 0, c"temp_slots_ >= 0");
    }

    #[inline]
    pub unsafe fn pop_temp_stack_slots(this: *mut Self) {
        if (*this).base.temp_slots > 0 {
            (*this).sp_delta = (*this).sp_delta.wrapping_sub((*this).base.temp_slots);
            (*this).base.temp_slots = 0;
        }
        check_eq!((*this).sp_delta, 0, c"sp_delta_ == 0");
        InterpreterState::clear_temps(&raw mut (*this).state);
    }

    #[inline]
    pub unsafe fn move_to_temp_location(this: *mut Self, source: *mut InstructionOperand, rep: MachineRepresentation) {
        if (*this).pending_scratch_use {
            Self::push(this, source);
        } else {
            InterpreterState::move_to_temp_location(&raw mut (*this).state, source);
        }
    }

    #[inline]
    pub unsafe fn move_temp_location_to(this: *mut Self, dest: *mut InstructionOperand, rep: MachineRepresentation) {
        if (*this).pending_scratch_use {
            Self::pop(this, dest, rep);
            (*this).pending_scratch_use = false;
        } else {
            InterpreterState::move_from_temp_location(&raw mut (*this).state, dest);
        }
    }

    #[inline]
    pub unsafe fn set_pending_move(this: *mut Self, move_: *mut MoveOperands) {
        if InstructionOperand::is_any_stack_slot(MoveOperands::source_mut(move_))
            && InstructionOperand::is_any_stack_slot(MoveOperands::destination_mut(move_))
        {
            (*this).pending_scratch_use = true;
        }
    }

    #[inline]
    pub unsafe fn assemble_move(
        this: *mut Self,
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) {
        let moves = Zone::make::<ParallelMove>((*this).zone, ParallelMove::new((*this).zone));
        ParallelMove::add_move(moves, source, destination);
        InterpreterState::execute_in_parallel(&raw mut (*this).state, moves);
    }

    #[inline]
    pub unsafe fn assemble_swap(
        this: *mut Self,
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) {
        let _cmp = cmp_eq_impl_machine_representation(
            (*LocationOperand::cast(source)).representation(),
            (*LocationOperand::cast(destination)).representation(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"LocationOperand::cast(source)->representation() == LocationOperand::cast(destination)->representation()"
        );
        let moves = Zone::make::<ParallelMove>((*this).zone, ParallelMove::new((*this).zone));
        ParallelMove::add_move(moves, source, destination);
        ParallelMove::add_move(moves, destination, source);
        InterpreterState::execute_in_parallel(&raw mut (*this).state, moves);
    }

    #[inline]
    pub unsafe fn assemble_parallel_move(this: *mut Self, moves: *const ParallelMove) {
        InterpreterState::execute_in_parallel(&raw mut (*this).state, moves);
    }

    #[inline]
    pub unsafe fn state(ret: *mut InterpreterState, this: *const Self) {
        InterpreterState::construct_copy(ret, &raw const (*this).state);
    }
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
    unsafe fn destroy(this: *mut MoveInterpreter) { MoveInterpreter::destroy(this) }
}

pub static MOVE_INTERPRETER_VTABLE: rt::Const<(rt::VTable<MoveInterpreterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveInterpreterVtable {
        destroy: MoveInterpreter::destroy,
        delete: |p0| unsafe {
            MoveInterpreter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        assemble_move: MoveInterpreter::assemble_move,
        assemble_swap: MoveInterpreter::assemble_swap,
        push: MoveInterpreter::push,
        pop: |p0, p1, p2| unsafe { MoveInterpreter::pop(p0, p1, MachineRepresentation::machine_representation(p2)) },
        pop_temp_stack_slots: MoveInterpreter::pop_temp_stack_slots,
        move_to_temp_location: |p0, p1, p2| unsafe {
            MoveInterpreter::move_to_temp_location(p0, p1, MachineRepresentation::machine_representation(p2))
        },
        move_temp_location_to: |p0, p1, p2| unsafe {
            MoveInterpreter::move_temp_location_to(p0, p1, MachineRepresentation::machine_representation(p2))
        },
        set_pending_move: MoveInterpreter::set_pending_move,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMoveCreator {
    /// min(num_alloctable_general_registers for each arch) == 5 from
    /// assembler-ia32.h
    pub max_index: i32,
    pub max_indices: i32,
    pub zone: *mut Zone,
    pub rng: *mut RandomNumberGenerator,
}

impl ParallelMoveCreator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, rng: *mut RandomNumberGenerator) -> Self {
        let mut this = Self { max_index: 5, max_indices: 0, zone, rng };
        this.max_indices = this.max_index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).zone }

    /// Creates a ParallelMove with 'size' random MoveOperands. Note that illegal
    /// moves will be rejected, so the actual number of MoveOperands may be less.
    #[inline]
    pub unsafe fn create(this: *mut Self, size: i32) -> *mut ParallelMove {
        let parallel_move = Zone::make::<ParallelMove>(Self::main_zone(this), ParallelMove::new(Self::main_zone(this)));
        // Valid ParallelMoves can't have interfering destination ops.
        rt::object!(destinations = SetInstructionOperandAllocator::construct());
        // Valid ParallelMoves can't have interfering source ops of different reps.
        rt::object!(sources = MapMachineRepresentation::construct());
        for _ in 0..size {
            let rep = Self::random_representation(this);
            let mut mo = MoveOperands::new(
                Self::create_random_operand(this, true, rep),
                Self::create_random_operand(this, false, rep),
            );
            if MoveOperands::is_redundant(&raw const mo) {
                continue;
            }
            let dst = MoveOperands::destination_mut(&raw mut mo) as *const InstructionOperand;
            let mut reject = false;
            // On architectures where FP register aliasing is non-simple, update the
            // destinations set with the float equivalents of the operand and check
            // that all destinations are unique and do not alias each other.
            if matches!(FP_ALIASING, AliasingKind::Combine)
                && InstructionOperand::is_fp_location_operand(MoveOperands::destination_mut(&raw mut mo))
            {
                rt::scoped!(VectorInstructionOperand, dst_fragments = VectorInstructionOperand::new());
                get_canonical_operands(dst, &raw mut dst_fragments);
                check!(!VectorInstructionOperand::empty(&raw const dst_fragments), c"!dst_fragments.empty()");
                let mut j: usize = 0;
                while j < VectorInstructionOperand::size(&raw const dst_fragments) {
                    if tree::eq_tree_const_iterator::<
                        InstructionOperand,
                        __tree_node<InstructionOperand, InstructionOperand>,
                    >(
                        SetInstructionOperandAllocator::find::<
                            __tree_node<InstructionOperand, InstructionOperand>,
                            __lazy_synth_three_way_comparator<CompareOperandModuloType, InstructionOperand>,
                            (),
                        >(
                            destinations, VectorInstructionOperand::index(&raw mut dst_fragments, j)
                        ),
                        SetInstructionOperandAllocator::end(destinations),
                    ) {
                        SetInstructionOperandAllocator::insert_instruction_operand(
                            destinations,
                            VectorInstructionOperand::index(&raw mut dst_fragments, j),
                        );
                    } else {
                        reject = true;
                        break;
                    }
                    j += 1;
                }
                // Update the sources map, and check that no FP source has multiple
                // representations.
                let src = MoveOperands::source_mut(&raw mut mo) as *const InstructionOperand;
                if InstructionOperand::is_fp_register(src) {
                    rt::scoped!(VectorInstructionOperand, src_fragments = VectorInstructionOperand::new());
                    let src_rep = LocationOperand::cast_instruction_operand(src).representation();
                    get_canonical_operands(src, &raw mut src_fragments);
                    check!(!VectorInstructionOperand::empty(&raw const src_fragments), c"!src_fragments.empty()");
                    let mut j: usize = 0;
                    while j < VectorInstructionOperand::size(&raw const src_fragments) {
                        let find_it = MapMachineRepresentation::find_instruction_operand(
                            sources,
                            VectorInstructionOperand::index(&raw mut src_fragments, j),
                        );
                        if ne::<InstructionOperand, MachineRepresentation, TreeNodeMachineRepresentation>(
                            find_it,
                            MapMachineRepresentation::end(sources),
                        ) && (*__map_iterator::<TreeIteratorMachineRepresentation>::arrow(&raw const find_it)).second
                            != src_rep
                        {
                            reject = true;
                            break;
                        }
                        MapMachineRepresentation::insert_pair::<
                            TreeNodeMachineRepresentation,
                            LazySynthThreeWayComparatorMachineRepresentation,
                        >(
                            sources,
                            &mut make_pair::<InstructionOperand, MachineRepresentation>(
                                *VectorInstructionOperand::index(&raw mut src_fragments, j),
                                src_rep,
                            ),
                        );
                        j += 1;
                    }
                }
            } else if tree::eq_tree_const_iterator::<
                InstructionOperand,
                __tree_node<InstructionOperand, InstructionOperand>,
            >(
                SetInstructionOperandAllocator::find::<
                    __tree_node<InstructionOperand, InstructionOperand>,
                    __lazy_synth_three_way_comparator<CompareOperandModuloType, InstructionOperand>,
                    (),
                >(destinations, dst),
                SetInstructionOperandAllocator::end(destinations),
            ) {
                SetInstructionOperandAllocator::insert_instruction_operand(destinations, dst);
            } else {
                reject = true;
            }
            if !reject {
                ParallelMove::add_move(
                    parallel_move,
                    MoveOperands::source_mut(&raw mut mo),
                    MoveOperands::destination_mut(&raw mut mo),
                );
            }
        }
        parallel_move
    }

    /// Creates a ParallelMove from a list of operand pairs. Even operands are
    /// destinations, odd ones are sources.
    #[inline]
    pub unsafe fn create_instruction_operand(
        this: *mut Self,
        operand_pairs: *const VectorInstructionOperand,
    ) -> *mut ParallelMove {
        let parallel_move = Zone::make::<ParallelMove>(Self::main_zone(this), ParallelMove::new(Self::main_zone(this)));
        let mut i: usize = 0;
        while i < VectorInstructionOperand::size(operand_pairs) {
            let dst = VectorInstructionOperand::index_const(operand_pairs, i);
            let src = VectorInstructionOperand::index_const(operand_pairs, i + 1);
            ParallelMove::add_move(parallel_move, src, dst);
            i = i.wrapping_add(2);
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn random_representation(this: *mut Self) -> MachineRepresentation {
        let index = RandomNumberGenerator::next_int_with_max((*this).rng, 6);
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
    pub unsafe fn get_valid_slot_index(this: *mut Self, rep: MachineRepresentation, index: i32) -> i32 {
        // The first group of slots are for non-FP values.
        if !is_floating_point(rep) {
            return index;
        }
        // The next group are for float values.
        let mut base = (*this).max_indices;
        if matches!(rep, MachineRepresentation::Float32) {
            return base.wrapping_add(index);
        }
        // Double values.
        base = base.wrapping_add((*this).max_indices);
        if matches!(rep, MachineRepresentation::Float64) {
            return base.wrapping_add(index.wrapping_mul(2));
        }
        // SIMD values
        base = base.wrapping_add((*this).max_indices.wrapping_mul(2));
        let _cmp = cmp_eq_impl_machine_representation(MachineRepresentation::Simd128, rep);
        rt::check!(_cmp, v8_fatal, c"MachineRepresentation::kSimd128 == rep");
        base.wrapping_add(index.wrapping_mul(4))
    }

    #[inline]
    pub unsafe fn create_random_operand(
        this: *mut Self,
        is_source: bool,
        rep: MachineRepresentation,
    ) -> InstructionOperand {
        let mut conf = RegisterConfiguration::default();
        let get_valid_register_code = CreateRandomOperandClosure { conf: &raw mut conf };
        let index = RandomNumberGenerator::next_int_with_max((*this).rng, (*this).max_index);
        // destination can't be Constant.
        match RandomNumberGenerator::next_int_with_max((*this).rng, if is_source { 3 } else { 2 }) {
            0 => {
                return AllocatedOperand::new(
                    LocationKind::STACK_SLOT,
                    rep,
                    Self::get_valid_slot_index(this, rep, index),
                )
                .base
                .base;
            }
            1 => {
                return AllocatedOperand::new(
                    LocationKind::REGISTER,
                    rep,
                    CreateRandomOperandClosure::call(&raw const get_valid_register_code, rep, index),
                )
                .base
                .base;
            }
            2 => return ConstantOperand::new(index).base,
            _ => {}
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRandomOperandClosure {
    pub conf: *mut *const RegisterConfiguration,
}

impl CreateRandomOperandClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, rep: MachineRepresentation, index: i32) -> i32 {
        match rep {
            MachineRepresentation::Float32 => RegisterConfiguration::get_allocatable_float_code(*(*this).conf, index),
            MachineRepresentation::Float64 => RegisterConfiguration::get_allocatable_double_code(*(*this).conf, index),
            MachineRepresentation::Simd128 => RegisterConfiguration::get_allocatable_simd128_code(*(*this).conf, index),
            _ => RegisterConfiguration::get_allocatable_general_code(*(*this).conf, index),
        }
    }
}

pub unsafe fn run_test(pm: *mut ParallelMove, zone: *mut Zone) {
    // Note: The gap resolver modifies the ParallelMove, so interpret first.
    rt::object!(mi1 = MoveInterpreter::construct(zone));
    MoveInterpreter::assemble_parallel_move(mi1, pm);
    rt::object!(mi2 = MoveInterpreter::construct(zone));
    let mut resolver = GapResolver::new(mi2 as *mut GapResolverAssembler);
    GapResolver::resolve(&raw mut resolver, pm);
    let mut mi2_state = rt::room!(InterpreterState);
    MoveInterpreter::state(&raw mut mi2_state, mi2);
    let _mi2_state = rt::guard(&raw mut mi2_state);
    let _cmp: bool = {
        rt::temp!(t, InterpreterState);
        MoveInterpreter::state(t.p(), mi1);
        cmp_eq_impl_8::<InterpreterState, *const InterpreterState>(t.live(), &raw const mi2_state)
    };
    rt::check!(_cmp, v8_fatal, c"mi1.state() == mi2_state");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestAliasingTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl GapResolverTestAliasingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // On platforms with simple aliasing, these parallel moves are ill-formed.
        if !matches!(FP_ALIASING, AliasingKind::Combine) {
            return;
        }
        let mut pmc = ParallelMoveCreator::new(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::random_number_generator(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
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
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        s2.base.base,
                        /* s2 <- s0 */ s0.base.base,
                        d0.base.base,
                        /* d0 <- d1 */ d1.base.base
                    ] as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size: 4
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d0.base.base,
                        /* d0 <- d1 */ d1.base.base,
                        s2.base.base,
                        /* s2 <- s0 */ s0.base.base
                    ] as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size: 4
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        s2.base.base,
                        /* s2 <- s1 */ s1.base.base,
                        d0.base.base,
                        /* d0 <- d1 */ d1.base.base
                    ] as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size: 4
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d0.base.base,
                        /* d0 <- d1 */ d1.base.base,
                        s2.base.base,
                        /* s2 <- s1 */ s1.base.base
                    ] as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size: 4
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // Two cycles involving a single d-register.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d0.base.base,
                        /* d0 <- d1 */ d1.base.base,
                        s2.base.base,
                        /* s2 <- s1 */ s1.base.base,
                        s3.base.base,
                        /* s3 <- s0 */ s0.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // Cycle with a float move that must be deferred until after swaps.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d0.base.base,
                        /* d0 <- d1 */ d1.base.base,
                        s2.base.base,
                        /* s2 <- s0 */ s0.base.base,
                        s3.base.base,
                        /* s3 <- s4  must be deferred */ s4.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // Cycles involving s-registers and a non-aliased d-register.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d16.base.base,
                        /* d16 <- d0 */ d0.base.base,
                        s1.base.base,
                        /* s1 <- s2 */ s2.base.base,
                        d1.base.base,
                        /* d1 <- d16 */ d16.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        s2.base.base,
                        /* s1 <- s2 */ s1.base.base,
                        d0.base.base,
                        /* d16 <- d0 */ d16.base.base,
                        d16.base.base,
                        /* d1 <- d16 */ d1.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d0.base.base,
                        /* d0 <- d16 */ d16.base.base,
                        d16.base.base,
                        /* s2 <- s0 */ d1.base.base,
                        s3.base.base,
                        /* d0 <- d1 */ s0.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // Cycle involving aliasing registers and a slot.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        d_slot.base.base,
                        /* dSlot <- d0 */ d0.base.base,
                        d1.base.base,
                        /* d1 <- dSlot */ d_slot.base.base,
                        s0.base.base,
                        /* s0 <- s3 */ s3.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGapResolverTestAliasingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GapResolverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Aliasing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                517,
            ),
            UniquePtrGapResolverTestAliasingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GapResolverTestAliasingTest>>(
                    TestFactoryImplVtable::<GapResolverTestAliasingTest>::new_gap_resolver_test_aliasing_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GapResolverTestAliasingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const GAP_RESOLVER_TEST_ALIASING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
        type_info: std::ptr::null(),
        slots: GapResolverTestAliasingTestVtable {
            destroy: GapResolverTestAliasingTest::destroy,
            delete: |p0| unsafe {
                GapResolverTestAliasingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GapResolverTestAliasingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Test parallel moves that change the frame layout. These typically happen when
/// preparing tail-calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestComplexParallelMovesTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl GapResolverTestComplexParallelMovesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pmc = ParallelMoveCreator::new(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::random_number_generator(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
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
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        w64_2.base.base,
                        /* - */ w64_5.base.base,
                        s128_1.base.base,
                        /* - */ s128_4.base.base,
                        s128_5.base.base,
                        /* - */ s128_2.base.base,
                        w64_3.base.base,
                        /* - */ w64_0.base.base
                    ] as *const [InstructionOperand; 8] as *const InstructionOperand,
                    __size: 8
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // Regression test for https://crbug.com/1335537.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        s128_5.base.base,
                        /* - */ s128_6.base.base,
                        s128_1.base.base,
                        /* - */ s128_6.base.base,
                        w64_6.base.base,
                        /* - */ w64_0.base.base
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size: 6
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // A cycle with 2 moves that should not use a swap, because the
        // interfering operands don't have the same base address.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        s128_1.base.base,
                        /* - */ s128_reg.base.base,
                        s128_reg.base.base,
                        /* - */ s128_2.base.base
                    ] as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size: 4
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        // Another cycle with 2 moves that should not use a swap, because the
        // interfering operands don't have the same representation.
        {
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        s128_2.base.base,
                        /* - */ s128_5.base.base,
                        w64_2.base.base,
                        /* - */ w64_5.base.base
                    ] as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size: 4
                })
            );
            run_test(
                ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            );
        }
        if matches!(FP_ALIASING, AliasingKind::Overlap) {
            let f32_reg0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 0);
            let s128_reg1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Simd128, 1);
            let f32_reg1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 1);
            // Cycle with a stack-to-stack move and a narrower-to-wider FP move.
            {
                rt::object!(
                    moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                        InstructionOperand,
                    > {
                        __begin: &[
                            s128_reg.base.base,
                            /* - */ s128_1.base.base,
                            s128_1.base.base,
                            /* - */ s128_5.base.base,
                            s128_5.base.base,
                            /* - */ s128_reg1.base.base,
                            s128_reg1.base.base,
                            /* - */ f32_reg0.base.base
                        ] as *const [InstructionOperand; 8]
                            as *const InstructionOperand,
                        __size: 8
                    })
                );
                run_test(
                    ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                    WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                );
            }
            // Cycle with a stack-to-stack move and a wider-to-narrower FP move.
            {
                rt::object!(
                    moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                        InstructionOperand,
                    > {
                        __begin: &[
                            s128_reg.base.base,
                            /* - */ s128_1.base.base,
                            s128_1.base.base,
                            /* - */ s128_5.base.base,
                            s128_5.base.base,
                            /* - */ f32_reg1.base.base,
                            f32_reg1.base.base,
                            /* - */ s128_reg.base.base
                        ] as *const [InstructionOperand; 8]
                            as *const InstructionOperand,
                        __size: 8
                    })
                );
                run_test(
                    ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                    WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                );
            }
            // A 2-move cycle between mixed-width FP operands must not use assemble_swap.
            {
                let f64_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Float64, 1);
                rt::object!(
                    moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                        InstructionOperand,
                    > {
                        __begin: &[
                            s128_reg.base.base,
                            /* - */ f64_slot.base.base,
                            f64_slot.base.base,
                            /* - */ s128_reg.base.base
                        ] as *const [InstructionOperand; 4]
                            as *const InstructionOperand,
                        __size: 4
                    })
                );
                run_test(
                    ParallelMoveCreator::create_instruction_operand(&raw mut pmc, moves),
                    WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                );
            }
        }
    }
}

pub static GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gap_resolver_test_complex_parallel_moves_test_test_info() {
    *GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGapResolverTestComplexParallelMovesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GapResolverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ComplexParallelMoves".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    630,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                630,
            ),
            UniquePtrGapResolverTestComplexParallelMovesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GapResolverTestComplexParallelMovesTest>>(TestFactoryImplVtable::<GapResolverTestComplexParallelMovesTest>::new_gap_resolver_test_complex_parallel_moves_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GapResolverTestComplexParallelMovesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const GAP_RESOLVER_TEST_COMPLEX_PARALLEL_MOVES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test parallel moves that change the frame layout. These typically happen when
        // preparing tail-calls.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: GapResolverTestComplexParallelMovesTestVtable {
        destroy: GapResolverTestComplexParallelMovesTest::destroy,
        delete: |p0| unsafe {
            GapResolverTestComplexParallelMovesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GapResolverTestComplexParallelMovesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTestFuzzResolverTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl GapResolverTestFuzzResolverTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pmc = ParallelMoveCreator::new(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::random_number_generator(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        for size in 0..80i32 {
            for _ in 0..50i32 {
                run_test(
                    ParallelMoveCreator::create(&raw mut pmc, size),
                    WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                );
            }
        }
    }
}

pub static GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gap_resolver_test_fuzz_resolver_test_test_info() {
    *GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGapResolverTestFuzzResolverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GapResolverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzResolver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    734,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                734,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                734,
            ),
            UniquePtrGapResolverTestFuzzResolverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GapResolverTestFuzzResolverTest>>(
                    TestFactoryImplVtable::<GapResolverTestFuzzResolverTest>::new_gap_resolver_test_fuzz_resolver_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GapResolverTestFuzzResolverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const GAP_RESOLVER_TEST_FUZZ_RESOLVER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: GapResolverTestFuzzResolverTestVtable {
        destroy: GapResolverTestFuzzResolverTest::destroy,
        delete: |p0| unsafe {
            GapResolverTestFuzzResolverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GapResolverTestFuzzResolverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
