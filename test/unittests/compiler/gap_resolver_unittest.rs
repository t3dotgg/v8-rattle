// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/gap-resolver-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::machine_type::{
    ElementSizeInPointers, IsFloatingPoint, IsSimd128, MachineRepresentation, machine_representation,
};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::kFPAliasing;
use crate::src::common::globals::aliasing_kind;
use crate::src::compiler::backend::gap_resolver::{GapResolver, GapResolver_Assembler};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, InstructionOperand, InstructionSequence, LocationOperand,
    LocationOperand_LocationKind, MoveOperands, ParallelMove,
};
use crate::src::copies::base::logging::{CmpEQImpl_44dc, CmpGEImpl_i32_i32};
use crate::src::copies::lib::__tree::op_eq___tree_const_iterator_a023_ref;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_MoveOperands_ptr;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_3467, make_unique_9bb7, make_unique_d822, unique_ptr_3300, unique_ptr_9ecf, unique_ptr_faa0,
};
use crate::test_::unittests::copies::lib::__utility::pair::make_pair_d2ae;
use crate::test_::unittests::copies::lib::__vector::vector::vector_InstructionOperand;
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_InstructionOperand;
use crate::test_::unittests::copies::lib::map::{
    __map_const_iterator_7125, __map_iterator_08e4, __map_iterator_f3a7, map_3020, map_Key_Key,
    op_eq_Key_Key_less_Key_cd27, op_eq___map_const_iterator_7125_ref, op_ne, op_ne___map_iterator_f3a7_ref,
};
use crate::test_::unittests::copies::lib::set::set_425b;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_5789, CmpEQImpl_AliasingKind_AliasingKind};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithIsolateAndZone, SuiteApiResolver_TestWithIsolateAndZone,
};
use crate::test_::unittests::test_utils::{TestWithIsolateAndZone, internal_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static GetRegConfig: rt::Const<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Const::new(Some(RegisterConfiguration::Default_));

// Fragments the given FP operand into an equivalent set of FP operands to
// simplify ParallelMove equivalence testing.
pub unsafe fn GetCanonicalOperands(op: *const InstructionOperand, fragments: *mut vector_InstructionOperand) {
    let _cmp = CmpEQImpl_AliasingKind_AliasingKind(kFPAliasing, aliasing_kind::kCombine);
    rt::check!(_cmp, V8_Fatal, c"kFPAliasing == AliasingKind::kCombine");
    rt::check!(InstructionOperand::IsFPLocationOperand(op), V8_Fatal, c"op.IsFPLocationOperand()");
    let loc = LocationOperand::cast_InstructionOperand_ref(op);
    let rep: MachineRepresentation = loc.representation();
    let mut base: i32 = -1;
    let aliases = RegisterConfiguration::GetAliases(
        rt::known(*GetRegConfig.p())(),
        rep,
        0,
        machine_representation::kFloat32,
        &raw mut base,
    );
    let _cmp = CmpLTImpl_i32_i32(0, aliases);
    rt::check!(_cmp, V8_Fatal, c"0 < aliases");
    let _cmp = CmpGEImpl_i32_i32(4, aliases);
    rt::check!(_cmp, V8_Fatal, c"4 >= aliases");
    let mut index: i32 = -1;
    let mut step: i32 = 1;
    if InstructionOperand::IsFPRegister(op) {
        index = loc.register_code().wrapping_mul(aliases);
    } else {
        index = loc.index();
        step = -1;
    }
    for i in 0..aliases {
        vector_InstructionOperand::__Cr_push_back_InstructionOperand_ref_0b9ec(
            fragments,
            &mut AllocatedOperand::new(
                loc.location_kind(),
                machine_representation::kFloat32,
                index.wrapping_add(i.wrapping_mul(step)),
            )
            .base
            .base,
        );
    }
}

// Fake frame size. The test's stack operand indices should be below this value.
// Stack slots above this value correspond to temporaries pushed by the gap
// resolver to resolve move cycles, and are ignored when comparing interpreter
// states.
pub const kLastFrameSlotId: i32 = 1000;

// The state of our move interpreter is the mapping of operands to values. Note
// that the actual values don't really matter, all we care about is equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterState {
    pub values_: map_Key_Key,
    pub scratch_: InterpreterState_Key,
}

impl rt::Destroy for InterpreterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterState) { InterpreterState::dtor(this) }
}

impl InterpreterState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_Key_Key::ctor(&raw mut (*this).values_);
        (*this).scratch_ = InterpreterState_Key { is_constant: false, rep: 0, kind: 0, index: 0 };
    }

    #[inline]
    pub unsafe fn ctor_InterpreterState_ref(this: *mut Self, p1: *const Self) {
        map_Key_Key::ctor_map_Key_Key_ref(&raw mut (*this).values_, &raw const (*p1).values_);
        (*this).scratch_ = (*p1).scratch_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_Key_Key::dtor(&raw mut (*this).values_); }

    #[inline]
    pub unsafe fn ExecuteInParallel(this: *mut Self, moves: *const ParallelMove) {
        let mut copy = rt::room!(Self);
        Self::ctor_InterpreterState_ref(&raw mut copy, this);
        let _copy = rt::guard(&raw mut copy);
        let range_1: *const ParallelMove = moves;
        for m in rt::values(
            ZoneVector_MoveOperands_ptr::begin_const(range_1 as *const ZoneVector_MoveOperands_ptr),
            ZoneVector_MoveOperands_ptr::end_const(range_1 as *const ZoneVector_MoveOperands_ptr),
        ) {
            rt::check!(!MoveOperands::IsRedundant(m), V8_Fatal, c"!m->IsRedundant()");
            let src: *const InstructionOperand = MoveOperands::source(m);
            let dst: *const InstructionOperand = MoveOperands::destination(m);
            if kFPAliasing == aliasing_kind::kCombine
                && InstructionOperand::IsFPLocationOperand(src)
                && InstructionOperand::IsFPLocationOperand(dst)
            {
                // Canonicalize FP location-location moves by fragmenting them into
                // an equivalent sequence of float32 moves, to simplify state
                // equivalence testing.
                let mut src_fragments = vector_InstructionOperand::new();
                let _src_fragments = rt::guard(&raw mut src_fragments);
                GetCanonicalOperands(src, &raw mut src_fragments);
                rt::check!(
                    !vector_InstructionOperand::empty(&raw const src_fragments),
                    V8_Fatal,
                    c"!src_fragments.empty()"
                );
                let mut dst_fragments = vector_InstructionOperand::new();
                let _dst_fragments = rt::guard(&raw mut dst_fragments);
                GetCanonicalOperands(dst, &raw mut dst_fragments);
                let _cmp = CmpEQImpl_usize_usize(
                    vector_InstructionOperand::size(&raw const src_fragments),
                    vector_InstructionOperand::size(&raw const dst_fragments),
                );
                rt::check!(_cmp, V8_Fatal, c"src_fragments.size() == dst_fragments.size()");
                let mut i: usize = 0;
                while i < vector_InstructionOperand::size(&raw const src_fragments) {
                    Self::write(
                        this,
                        vector_InstructionOperand::op_index(&raw mut dst_fragments, i),
                        Self::read(&raw const copy, vector_InstructionOperand::op_index(&raw mut src_fragments, i)),
                    );
                    i = i.wrapping_add(1);
                }
                continue;
            }
            // All other moves.
            Self::write(this, dst, Self::read(&raw const copy, src));
        }
    }

    #[inline]
    pub unsafe fn ExecuteMove(
        this: *mut Self,
        mut zone: *mut Zone,
        source: *mut InstructionOperand,
        dest: *mut InstructionOperand,
    ) {
        let moves = Zone::internal_New_ParallelMove_Zone_ptr_ref_Zone_ptr_ref_102_f20ec(zone, &raw mut zone);
        ParallelMove::AddMove(moves, source, dest);
        Self::ExecuteInParallel(this, moves);
    }

    #[inline]
    pub unsafe fn MoveToTempLocation(this: *mut Self, source: *mut InstructionOperand) {
        (*this).scratch_ = Self::KeyFor(source);
    }

    #[inline]
    pub unsafe fn MoveFromTempLocation(this: *mut Self, dst: *mut InstructionOperand) {
        let src = AllocatedOperand::new((*this).scratch_.kind, (*this).scratch_.rep, (*this).scratch_.index);
        if kFPAliasing == aliasing_kind::kCombine
            && InstructionOperand::IsFPLocationOperand(&raw const src.base.base)
            && InstructionOperand::IsFPLocationOperand(dst)
        {
            // Canonicalize FP location-location moves by fragmenting them into
            // an equivalent sequence of float32 moves, to simplify state
            // equivalence testing.
            let mut src_fragments = vector_InstructionOperand::new();
            let _src_fragments = rt::guard(&raw mut src_fragments);
            GetCanonicalOperands(&raw const src.base.base, &raw mut src_fragments);
            rt::check!(
                !vector_InstructionOperand::empty(&raw const src_fragments),
                V8_Fatal,
                c"!src_fragments.empty()"
            );
            let mut dst_fragments = vector_InstructionOperand::new();
            let _dst_fragments = rt::guard(&raw mut dst_fragments);
            GetCanonicalOperands(dst, &raw mut dst_fragments);
            let _cmp = CmpEQImpl_usize_usize(
                vector_InstructionOperand::size(&raw const src_fragments),
                vector_InstructionOperand::size(&raw const dst_fragments),
            );
            rt::check!(_cmp, V8_Fatal, c"src_fragments.size() == dst_fragments.size()");
            let mut i: usize = 0;
            while i < vector_InstructionOperand::size(&raw const src_fragments) {
                Self::write(
                    this,
                    vector_InstructionOperand::op_index(&raw mut dst_fragments, i),
                    Self::KeyFor(vector_InstructionOperand::op_index(&raw mut src_fragments, i)),
                );
                i = i.wrapping_add(1);
            }
            return;
        }
        Self::write(this, dst, (*this).scratch_);
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_Key_Key_less_Key_cd27(&raw const (*this).values_, &raw const (*other).values_)
    }

    // Clear stack operands above kLastFrameSlotId. They correspond to temporaries
    // pushed by the gap resolver to break cycles.
    #[inline]
    pub unsafe fn ClearTemps(this: *mut Self) {
        let mut it = map_Key_Key::begin(&raw mut (*this).values_);
        while op_ne(it, map_Key_Key::end(&raw mut (*this).values_)) {
            if (*__map_iterator_08e4::op_arrow(&raw const it)).first.kind as i32 == LocationOperand::STACK_SLOT as i32
                && (*__map_iterator_08e4::op_arrow(&raw const it)).first.index >= kLastFrameSlotId
            {
                it = map_Key_Key::erase___map_iterator_08e4(&raw mut (*this).values_, it);
            } else {
                __map_iterator_08e4::op_post_inc(&raw mut it, 0);
            }
        }
    }
}

// struct for mapping operands to a unique value, that makes it easier to
// detect illegal parallel moves, and to evaluate moves for equivalence. This
// is a one way transformation. All general register and slot operands are
// mapped to the default representation. FP registers and slots are mapped to
// float64 except on architectures with non-simple FP register aliasing, where
// the actual representation is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterState_Key {
    pub is_constant: bool,
    pub rep: MachineRepresentation,
    pub kind: LocationOperand_LocationKind,
    pub index: i32,
}

impl InterpreterState_Key {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool {
        if self.is_constant != other.is_constant {
            return self.is_constant;
        }
        if self.rep != other.rep {
            return self.rep < other.rep;
        }
        if self.kind as i32 != other.kind as i32 {
            return (self.kind as i32) < other.kind as i32;
        }
        self.index < other.index
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.is_constant == other.is_constant
            && self.rep == other.rep
            && self.kind as i32 == other.kind as i32
            && self.index == other.index
    }
}

impl InterpreterState {
    #[inline]
    pub unsafe fn read(this: *const Self, op: *const InstructionOperand) -> InterpreterState_Key {
        let it = map_Key_Key::find(&raw const (*this).values_, &Self::KeyFor(op));
        if op_eq___map_const_iterator_7125_ref(it, map_Key_Key::end_const(&raw const (*this).values_)) {
            Self::ValueFor(op)
        } else {
            (*__map_const_iterator_7125::op_arrow(&raw const it)).second
        }
    }

    #[inline]
    pub unsafe fn write(this: *mut Self, dst: *const InstructionOperand, v: InterpreterState_Key) {
        if v.op_eq(Self::ValueFor(dst)) {
            map_Key_Key::erase(&raw mut (*this).values_, &Self::KeyFor(dst));
        } else {
            *map_Key_Key::op_index(&raw mut (*this).values_, &mut Self::KeyFor(dst)) = v;
        }
    }

    #[inline]
    pub unsafe fn KeyFor(op: *const InstructionOperand) -> InterpreterState_Key {
        let is_constant: bool = (*op).IsConstant();
        let mut rep = InstructionSequence::DefaultRepresentation();
        let mut kind: LocationOperand_LocationKind = 0;
        let mut index: i32 = 0;
        if !is_constant {
            let loc_op = LocationOperand::cast_InstructionOperand_ref(op);
            // Preserve FP representation when FP register aliasing is complex.
            // Otherwise, canonicalize to kFloat64.
            if IsFloatingPoint(loc_op.representation()) {
                if kFPAliasing == aliasing_kind::kIndependent {
                    rep = if IsSimd128(loc_op.representation()) {
                        machine_representation::kSimd128
                    } else {
                        machine_representation::kFloat64
                    };
                } else if kFPAliasing == aliasing_kind::kOverlap {
                    rep = machine_representation::kFloat64;
                } else {
                    rep = loc_op.representation();
                }
            }
            if InstructionOperand::IsAnyRegister(&raw const loc_op.base) {
                index = loc_op.register_code();
            } else {
                index = loc_op.index();
            }
            kind = loc_op.location_kind();
        } else {
            index = ConstantOperand::cast_InstructionOperand_ref(op).virtual_register();
            kind = LocationOperand::REGISTER;
        }
        let key = InterpreterState_Key { is_constant, rep, kind, index };
        key
    }

    #[inline]
    pub unsafe fn ValueFor(op: *const InstructionOperand) -> InterpreterState_Key { Self::KeyFor(op) }
}

// An abstract interpreter for moves, swaps and parallel moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveInterpreter {
    pub base: GapResolver_Assembler,
    pub zone_: *mut Zone,
    pub state_: InterpreterState,
    pub sp_delta_: i32,
    pub pending_scratch_use_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveInterpreter_vtable {
    pub destroy: unsafe fn(*mut MoveInterpreter),
    pub delete: unsafe fn(*mut MoveInterpreter),
    pub AssembleMove: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, *mut InstructionOperand),
    pub AssembleSwap: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, *mut InstructionOperand),
    pub Push: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand) -> AllocatedOperand,
    pub Pop: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, MachineRepresentation),
    pub PopTempStackSlots: unsafe fn(*mut MoveInterpreter),
    pub MoveToTempLocation: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, MachineRepresentation),
    pub MoveTempLocationTo: unsafe fn(*mut MoveInterpreter, *mut InstructionOperand, MachineRepresentation),
    pub SetPendingMove: unsafe fn(*mut MoveInterpreter, *mut MoveOperands),
}

impl rt::Destroy for MoveInterpreter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MoveInterpreter) { MoveInterpreter::dtor(this) }
}

pub static MoveInterpreter_VTABLE: rt::Const<(rt::VTable<MoveInterpreter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveInterpreter_vtable {
        destroy: MoveInterpreter::dtor,
        delete: |p0| unsafe {
            MoveInterpreter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssembleMove: MoveInterpreter::AssembleMove,
        AssembleSwap: MoveInterpreter::AssembleSwap,
        Push: MoveInterpreter::Push,
        Pop: MoveInterpreter::Pop,
        PopTempStackSlots: MoveInterpreter::PopTempStackSlots,
        MoveToTempLocation: MoveInterpreter::MoveToTempLocation,
        MoveTempLocationTo: MoveInterpreter::MoveTempLocationTo,
        SetPendingMove: MoveInterpreter::SetPendingMove,
    },
},));

impl MoveInterpreter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MoveInterpreter_VTABLE.0.0.slots as *const rt::Table;
        InterpreterState::dtor(&raw mut (*this).state_);
        GapResolver_Assembler::dtor(this as *mut GapResolver_Assembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        *(this as *mut GapResolver_Assembler) = GapResolver_Assembler::new();
        (*this).base.vptr = &raw const MoveInterpreter_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone_ = zone;
        InterpreterState::ctor(&raw mut (*this).state_);
        (*this).sp_delta_ = 0;
        (*this).pending_scratch_use_ = false;
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, source: *mut InstructionOperand) -> AllocatedOperand {
        let rep: MachineRepresentation =
            (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(source)).representation();
        let new_slots = ElementSizeInPointers(rep);
        let mut stack_slot = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            rep,
            kLastFrameSlotId.wrapping_add((*this).sp_delta_).wrapping_add(new_slots),
        );
        let moves = Zone::internal_New_ParallelMove_Zone_ptr_ref_Zone_ptr_ref_102_03cf2(
            (*this).zone_,
            &raw const (*this).zone_,
        );
        ParallelMove::AddMove(moves, source, &raw const stack_slot.base.base);
        InterpreterState::ExecuteMove(&raw mut (*this).state_, (*this).zone_, source, &raw mut stack_slot.base.base);
        (*this).sp_delta_ = (*this).sp_delta_.wrapping_add(new_slots);
        (*this).base.temp_slots_ = (*this).base.temp_slots_.wrapping_add(new_slots);
        stack_slot
    }

    #[inline]
    pub unsafe fn Pop(this: *mut Self, dest: *mut InstructionOperand, rep: MachineRepresentation) {
        let dropped_slots = ElementSizeInPointers(rep);
        let temp_slot: i32 = kLastFrameSlotId.wrapping_add((*this).sp_delta_);
        let mut stack_slot = AllocatedOperand::new(LocationOperand::STACK_SLOT, rep, temp_slot);
        InterpreterState::ExecuteMove(&raw mut (*this).state_, (*this).zone_, &raw mut stack_slot.base.base, dest);
        (*this).sp_delta_ = (*this).sp_delta_.wrapping_sub(dropped_slots);
        (*this).base.temp_slots_ = (*this).base.temp_slots_.wrapping_sub(dropped_slots);
        let _cmp = CmpGEImpl_i32_i32((*this).base.temp_slots_, 0);
        rt::check!(_cmp, V8_Fatal, c"temp_slots_ >= 0");
    }

    #[inline]
    pub unsafe fn PopTempStackSlots(this: *mut Self) {
        if (*this).base.temp_slots_ > 0 {
            (*this).sp_delta_ = (*this).sp_delta_.wrapping_sub((*this).base.temp_slots_);
            (*this).base.temp_slots_ = 0;
        }
        let _cmp = CmpEQImpl_i32_i32((*this).sp_delta_, 0);
        rt::check!(_cmp, V8_Fatal, c"sp_delta_ == 0");
        InterpreterState::ClearTemps(&raw mut (*this).state_);
    }

    #[inline]
    pub unsafe fn MoveToTempLocation(this: *mut Self, source: *mut InstructionOperand, rep: MachineRepresentation) {
        if (*this).pending_scratch_use_ {
            Self::Push(this, source);
        } else {
            InterpreterState::MoveToTempLocation(&raw mut (*this).state_, source);
        }
    }

    #[inline]
    pub unsafe fn MoveTempLocationTo(this: *mut Self, dest: *mut InstructionOperand, rep: MachineRepresentation) {
        if (*this).pending_scratch_use_ {
            Self::Pop(this, dest, rep);
            (*this).pending_scratch_use_ = false;
        } else {
            InterpreterState::MoveFromTempLocation(&raw mut (*this).state_, dest);
        }
    }

    #[inline]
    pub unsafe fn SetPendingMove(this: *mut Self, move_: *mut MoveOperands) {
        if InstructionOperand::IsAnyStackSlot(MoveOperands::source(move_))
            && InstructionOperand::IsAnyStackSlot(MoveOperands::destination(move_))
        {
            (*this).pending_scratch_use_ = true;
        }
    }

    #[inline]
    pub unsafe fn AssembleMove(this: *mut Self, source: *mut InstructionOperand, destination: *mut InstructionOperand) {
        let moves = Zone::internal_New_ParallelMove_Zone_ptr_ref_Zone_ptr_ref_102_03cf2(
            (*this).zone_,
            &raw const (*this).zone_,
        );
        ParallelMove::AddMove(moves, source, destination);
        InterpreterState::ExecuteInParallel(&raw mut (*this).state_, moves);
    }

    #[inline]
    pub unsafe fn AssembleSwap(this: *mut Self, source: *mut InstructionOperand, destination: *mut InstructionOperand) {
        let _cmp = CmpEQImpl_44dc(
            (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(source)).representation(),
            (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(destination)).representation(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"LocationOperand::cast(source)->representation() == LocationOperand::cast(destination)->representation()"
        );
        let moves = Zone::internal_New_ParallelMove_Zone_ptr_ref_Zone_ptr_ref_102_03cf2(
            (*this).zone_,
            &raw const (*this).zone_,
        );
        ParallelMove::AddMove(moves, source, destination);
        ParallelMove::AddMove(moves, destination, source);
        InterpreterState::ExecuteInParallel(&raw mut (*this).state_, moves);
    }

    #[inline]
    pub unsafe fn AssembleParallelMove(this: *mut Self, moves: *const ParallelMove) {
        InterpreterState::ExecuteInParallel(&raw mut (*this).state_, moves);
    }

    #[inline]
    pub unsafe fn state(ret: *mut InterpreterState, this: *const Self) {
        InterpreterState::ctor_InterpreterState_ref(ret, &raw const (*this).state_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMoveCreator {
    // min(num_alloctable_general_registers for each arch) == 5 from
    // assembler-ia32.h
    pub kMaxIndex: i32,
    pub kMaxIndices: i32,
    pub zone_: *mut Zone,
    pub rng_: *mut RandomNumberGenerator,
}

impl ParallelMoveCreator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, rng: *mut RandomNumberGenerator) -> Self {
        let mut this = Self { kMaxIndex: 5, kMaxIndices: 0, zone_: zone, rng_: rng };
        this.kMaxIndices = this.kMaxIndex.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    // Creates a ParallelMove with 'size' random MoveOperands. Note that illegal
    // moves will be rejected, so the actual number of MoveOperands may be less.
    #[inline]
    pub unsafe fn Create(this: *mut Self, size: i32) -> *mut ParallelMove {
        let parallel_move = Zone::New_ParallelMove_Zone_ptr(Self::main_zone(this), &mut Self::main_zone(this));
        // Valid ParallelMoves can't have interfering destination ops.
        let mut destinations = rt::room!(set_425b);
        set_425b::ctor(&raw mut destinations);
        let _destinations = rt::guard(&raw mut destinations);
        // Valid ParallelMoves can't have interfering source ops of different reps.
        let mut sources = rt::room!(map_3020);
        map_3020::ctor(&raw mut sources);
        let _sources = rt::guard(&raw mut sources);
        for _ in 0..size {
            let rep = Self::RandomRepresentation(this);
            let mut mo = MoveOperands::new(
                Self::CreateRandomOperand(this, true, rep),
                Self::CreateRandomOperand(this, false, rep),
            );
            if MoveOperands::IsRedundant(&raw const mo) {
                continue;
            }
            let dst: *const InstructionOperand = MoveOperands::destination(&raw mut mo);
            let mut reject: bool = false;
            // On architectures where FP register aliasing is non-simple, update the
            // destinations set with the float equivalents of the operand and check
            // that all destinations are unique and do not alias each other.
            if kFPAliasing == aliasing_kind::kCombine
                && InstructionOperand::IsFPLocationOperand(MoveOperands::destination(&raw mut mo))
            {
                let mut dst_fragments = vector_InstructionOperand::new();
                let _dst_fragments = rt::guard(&raw mut dst_fragments);
                GetCanonicalOperands(dst, &raw mut dst_fragments);
                rt::check!(
                    !vector_InstructionOperand::empty(&raw const dst_fragments),
                    V8_Fatal,
                    c"!dst_fragments.empty()"
                );
                let mut j: usize = 0;
                while j < vector_InstructionOperand::size(&raw const dst_fragments) {
                    if op_eq___tree_const_iterator_a023_ref(
                        set_425b::find(
                            &raw mut destinations,
                            vector_InstructionOperand::op_index(&raw mut dst_fragments, j),
                        ),
                        set_425b::end(&raw mut destinations),
                    ) {
                        set_425b::insert(
                            &raw mut destinations,
                            vector_InstructionOperand::op_index(&raw mut dst_fragments, j),
                        );
                    } else {
                        reject = true;
                        break;
                    }
                    j = j.wrapping_add(1);
                }
                // Update the sources map, and check that no FP source has multiple
                // representations.
                let src: *const InstructionOperand = MoveOperands::source(&raw mut mo);
                if InstructionOperand::IsFPRegister(src) {
                    let mut src_fragments = vector_InstructionOperand::new();
                    let _src_fragments = rt::guard(&raw mut src_fragments);
                    let src_rep: MachineRepresentation =
                        LocationOperand::cast_InstructionOperand_ref(src).representation();
                    GetCanonicalOperands(src, &raw mut src_fragments);
                    rt::check!(
                        !vector_InstructionOperand::empty(&raw const src_fragments),
                        V8_Fatal,
                        c"!src_fragments.empty()"
                    );
                    let mut j: usize = 0;
                    while j < vector_InstructionOperand::size(&raw const src_fragments) {
                        let find_it = map_3020::find(
                            &raw mut sources,
                            vector_InstructionOperand::op_index(&raw mut src_fragments, j),
                        );
                        if op_ne___map_iterator_f3a7_ref(find_it, map_3020::end(&raw mut sources))
                            && (*__map_iterator_f3a7::op_arrow(&raw const find_it)).second != src_rep
                        {
                            reject = true;
                            break;
                        }
                        map_3020::insert_e142(
                            &raw mut sources,
                            &mut make_pair_d2ae(
                                *vector_InstructionOperand::op_index(&raw mut src_fragments, j),
                                src_rep,
                            ),
                        );
                        j = j.wrapping_add(1);
                    }
                }
            } else if op_eq___tree_const_iterator_a023_ref(
                set_425b::find(&raw mut destinations, dst),
                set_425b::end(&raw mut destinations),
            ) {
                set_425b::insert(&raw mut destinations, dst);
            } else {
                reject = true;
            }
            if !reject {
                ParallelMove::AddMove(
                    parallel_move,
                    MoveOperands::source(&raw mut mo),
                    MoveOperands::destination(&raw mut mo),
                );
            }
        }
        parallel_move
    }

    // Creates a ParallelMove from a list of operand pairs. Even operands are
    // destinations, odd ones are sources.
    #[inline]
    pub unsafe fn Create_vector_InstructionOperand_ref(
        this: *mut Self,
        operand_pairs: *const vector_InstructionOperand,
    ) -> *mut ParallelMove {
        let parallel_move = Zone::New_ParallelMove_Zone_ptr(Self::main_zone(this), &mut Self::main_zone(this));
        let mut i: usize = 0;
        while i < vector_InstructionOperand::size(operand_pairs) {
            let dst: *const InstructionOperand = vector_InstructionOperand::op_index_const(operand_pairs, i);
            let src: *const InstructionOperand =
                vector_InstructionOperand::op_index_const(operand_pairs, i.wrapping_add(1));
            ParallelMove::AddMove(parallel_move, src, dst);
            i = i.wrapping_add(2);
        }
        parallel_move
    }

    #[inline]
    pub unsafe fn RandomRepresentation(this: *mut Self) -> MachineRepresentation {
        let index = RandomNumberGenerator::NextInt_i32((*this).rng_, 6);
        match index {
            0 => return machine_representation::kWord32,
            1 => return machine_representation::kWord64,
            2 => return machine_representation::kFloat32,
            3 => return machine_representation::kFloat64,
            4 => return machine_representation::kSimd128,
            5 => return machine_representation::kTagged,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // Non-FP slots shouldn't overlap FP slots.
    // FP slots with different representations shouldn't overlap.
    #[inline]
    pub unsafe fn GetValidSlotIndex(this: *mut Self, rep: MachineRepresentation, index: i32) -> i32 {
        // The first group of slots are for non-FP values.
        if !IsFloatingPoint(rep) {
            return index;
        }
        // The next group are for float values.
        let mut base = (*this).kMaxIndices;
        if rep == machine_representation::kFloat32 {
            return base.wrapping_add(index);
        }
        // Double values.
        base = base.wrapping_add((*this).kMaxIndices);
        if rep == machine_representation::kFloat64 {
            return base.wrapping_add(index.wrapping_mul(2));
        }
        // SIMD values
        base = base.wrapping_add((*this).kMaxIndices.wrapping_mul(2));
        let _cmp = CmpEQImpl_44dc(machine_representation::kSimd128, rep);
        rt::check!(_cmp, V8_Fatal, c"MachineRepresentation::kSimd128 == rep");
        base.wrapping_add(index.wrapping_mul(4))
    }

    #[inline]
    pub unsafe fn CreateRandomOperand(
        this: *mut Self,
        is_source: bool,
        rep: MachineRepresentation,
    ) -> InstructionOperand {
        let mut conf = RegisterConfiguration::Default_();
        let GetValidRegisterCode = ParallelMoveCreator_CreateRandomOperand_Lambda { conf: &raw mut conf };
        let index = RandomNumberGenerator::NextInt_i32((*this).rng_, (*this).kMaxIndex);
        // destination can't be Constant.
        match RandomNumberGenerator::NextInt_i32((*this).rng_, if is_source { 3 } else { 2 }) {
            0 => {
                return AllocatedOperand::new(
                    LocationOperand::STACK_SLOT,
                    rep,
                    Self::GetValidSlotIndex(this, rep, index),
                )
                .base
                .base;
            }
            1 => {
                return AllocatedOperand::new(
                    LocationOperand::REGISTER,
                    rep,
                    ParallelMoveCreator_CreateRandomOperand_Lambda::call(&raw const GetValidRegisterCode, rep, index),
                )
                .base
                .base;
            }
            2 => return ConstantOperand::new(index).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMoveCreator_CreateRandomOperand_Lambda {
    pub conf: *mut *const RegisterConfiguration,
}

impl ParallelMoveCreator_CreateRandomOperand_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, rep: MachineRepresentation, index: i32) -> i32 {
        match rep {
            machine_representation::kFloat32 => RegisterConfiguration::GetAllocatableFloatCode(*(*this).conf, index),
            machine_representation::kFloat64 => RegisterConfiguration::GetAllocatableDoubleCode(*(*this).conf, index),
            machine_representation::kSimd128 => RegisterConfiguration::GetAllocatableSimd128Code(*(*this).conf, index),
            _ => RegisterConfiguration::GetAllocatableGeneralCode(*(*this).conf, index),
        }
    }
}

pub unsafe fn RunTest(pm: *mut ParallelMove, zone: *mut Zone) {
    // Note: The gap resolver modifies the ParallelMove, so interpret first.
    let mut mi1 = rt::room!(MoveInterpreter);
    MoveInterpreter::ctor(&raw mut mi1, zone);
    let _mi1 = rt::guard(&raw mut mi1);
    MoveInterpreter::AssembleParallelMove(&raw mut mi1, pm);
    let mut mi2 = rt::room!(MoveInterpreter);
    MoveInterpreter::ctor(&raw mut mi2, zone);
    let _mi2 = rt::guard(&raw mut mi2);
    let mut resolver = GapResolver::new(&raw mut mi2 as *mut GapResolver_Assembler);
    GapResolver::Resolve(&raw mut resolver, pm);
    let mut mi2_state = rt::room!(InterpreterState);
    MoveInterpreter::state(&raw mut mi2_state, &raw const mi2);
    let _mi2_state = rt::guard(&raw mut mi2_state);
    let _cmp: bool = {
        rt::temp!(t_1, InterpreterState);
        MoveInterpreter::state(t_1.p(), &raw const mi1);
        CmpEQImpl_5789(t_1.live(), &raw const mi2_state)
    };
    rt::check!(_cmp, V8_Fatal, c"mi1.state() == mi2_state");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTest_Aliasing_Test {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTest_Aliasing_Test_vtable {
    pub destroy: unsafe fn(*mut GapResolverTest_Aliasing_Test),
    pub delete: unsafe fn(*mut GapResolverTest_Aliasing_Test),
    pub SetUp: unsafe fn(*mut GapResolverTest_Aliasing_Test),
    pub TearDown: unsafe fn(*mut GapResolverTest_Aliasing_Test),
    pub TestBody: unsafe fn(*mut GapResolverTest_Aliasing_Test),
    pub Setup: unsafe fn(*mut GapResolverTest_Aliasing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GapResolverTest_Aliasing_Test_VTABLE: rt::Const<(rt::VTable<GapResolverTest_Aliasing_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GapResolverTest_Aliasing_Test_vtable {
            destroy: GapResolverTest_Aliasing_Test::dtor,
            delete: |p0| unsafe {
                GapResolverTest_Aliasing_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GapResolverTest_Aliasing_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GapResolverTest_Aliasing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const GapResolverTest_Aliasing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // On platforms with simple aliasing, these parallel moves are ill-formed.
        if kFPAliasing != aliasing_kind::kCombine {
            return;
        }
        let mut pmc = ParallelMoveCreator::new(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            internal_TestWithIsolate::random_number_generator(this as *const internal_TestWithIsolate),
        );
        let s0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 0);
        let s1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 1);
        let s2 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 2);
        let s3 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 3);
        let s4 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 4);
        let d0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat64, 0);
        let d1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat64, 1);
        let d16 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat64, 16);
        // Double slots must be odd to match frame allocation.
        let dSlot = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kFloat64, 3);
        // Cycles involving s- and d-registers.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[s2.base.base, s0.base.base, d0.base.base, d1.base.base]
                        as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size_: 4,
                },
            );
            let _moves = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[d0.base.base, d1.base.base, s2.base.base, s0.base.base]
                        as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size_: 4,
                },
            );
            let _moves_2 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[s2.base.base, s1.base.base, d0.base.base, d1.base.base]
                        as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size_: 4,
                },
            );
            let _moves_3 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[d0.base.base, d1.base.base, s2.base.base, s1.base.base]
                        as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size_: 4,
                },
            );
            let _moves_4 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // Two cycles involving a single d-register.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[d0.base.base, d1.base.base, s2.base.base, s1.base.base, s3.base.base, s0.base.base]
                        as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_5 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // Cycle with a float move that must be deferred until after swaps.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[d0.base.base, d1.base.base, s2.base.base, s0.base.base, s3.base.base, s4.base.base]
                        as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_6 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // Cycles involving s-registers and a non-aliased d-register.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[d16.base.base, d0.base.base, s1.base.base, s2.base.base, d1.base.base, d16.base.base]
                        as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_7 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[s2.base.base, s1.base.base, d0.base.base, d16.base.base, d16.base.base, d1.base.base]
                        as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_8 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[d0.base.base, d16.base.base, d16.base.base, d1.base.base, s3.base.base, s0.base.base]
                        as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_9 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // Cycle involving aliasing registers and a slot.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[
                        dSlot.base.base,
                        d0.base.base,
                        d1.base.base,
                        dSlot.base.base,
                        s0.base.base,
                        s3.base.base,
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_10 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
    }
}

pub static GapResolverTest_Aliasing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GapResolverTest_Aliasing_Test_test_info_() {
    *GapResolverTest_Aliasing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3300);
        string::ctor_0(t_1.p(), c"GapResolverTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Aliasing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                517,
            ),
            unique_ptr_3300::release({
                *t_4.p() = make_unique_d822();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GapResolverTest_Aliasing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTest_ComplexParallelMoves_Test {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTest_ComplexParallelMoves_Test_vtable {
    pub destroy: unsafe fn(*mut GapResolverTest_ComplexParallelMoves_Test),
    pub delete: unsafe fn(*mut GapResolverTest_ComplexParallelMoves_Test),
    pub SetUp: unsafe fn(*mut GapResolverTest_ComplexParallelMoves_Test),
    pub TearDown: unsafe fn(*mut GapResolverTest_ComplexParallelMoves_Test),
    pub TestBody: unsafe fn(*mut GapResolverTest_ComplexParallelMoves_Test),
    pub Setup: unsafe fn(*mut GapResolverTest_ComplexParallelMoves_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GapResolverTest_ComplexParallelMoves_Test_VTABLE: rt::Const<(
    rt::VTable<GapResolverTest_ComplexParallelMoves_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GapResolverTest_ComplexParallelMoves_Test_vtable {
        destroy: GapResolverTest_ComplexParallelMoves_Test::dtor,
        delete: |p0| unsafe {
            GapResolverTest_ComplexParallelMoves_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GapResolverTest_ComplexParallelMoves_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GapResolverTest_ComplexParallelMoves_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const GapResolverTest_ComplexParallelMoves_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pmc = ParallelMoveCreator::new(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            internal_TestWithIsolate::random_number_generator(this as *const internal_TestWithIsolate),
        );
        let w64_2 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, 2);
        let w64_5 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, 5);
        let s128_1 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, 1);
        let s128_4 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, 4);
        let s128_5 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, 5);
        let s128_2 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, 2);
        let w64_3 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, 3);
        let w64_0 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, 0);
        let s128_6 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, 6);
        let w64_6 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord64, 6);
        let s128_reg = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kSimd128, 0);
        {
            // A parallel move with multiple cycles that requires > 1 temporary
            // location.
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[
                        w64_2.base.base,
                        w64_5.base.base,
                        s128_1.base.base,
                        s128_4.base.base,
                        s128_5.base.base,
                        s128_2.base.base,
                        w64_3.base.base,
                        w64_0.base.base,
                    ] as *const [InstructionOperand; 8] as *const InstructionOperand,
                    __size_: 8,
                },
            );
            let _moves = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // Regression test for https://crbug.com/1335537.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[
                        s128_5.base.base,
                        s128_6.base.base,
                        s128_1.base.base,
                        s128_6.base.base,
                        w64_6.base.base,
                        w64_0.base.base,
                    ] as *const [InstructionOperand; 6] as *const InstructionOperand,
                    __size_: 6,
                },
            );
            let _moves_2 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // A cycle with 2 moves that should not use a swap, because the
        // interfering operands don't have the same base address.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[s128_1.base.base, s128_reg.base.base, s128_reg.base.base, s128_2.base.base]
                        as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size_: 4,
                },
            );
            let _moves_3 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        // Another cycle with 2 moves that should not use a swap, because the
        // interfering operands don't have the same representation.
        {
            let mut moves = rt::room!(vector_InstructionOperand);
            vector_InstructionOperand::ctor(
                &raw mut moves,
                initializer_list_InstructionOperand {
                    __begin_: &[s128_2.base.base, s128_5.base.base, w64_2.base.base, w64_5.base.base]
                        as *const [InstructionOperand; 4] as *const InstructionOperand,
                    __size_: 4,
                },
            );
            let _moves_4 = rt::guard(&raw mut moves);
            RunTest(
                ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            );
        }
        if kFPAliasing == aliasing_kind::kOverlap {
            let f32_reg0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 0);
            let s128_reg1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kSimd128, 1);
            let f32_reg1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 1);
            // Cycle with a stack-to-stack move and a narrower-to-wider FP move.
            {
                let mut moves = rt::room!(vector_InstructionOperand);
                vector_InstructionOperand::ctor(
                    &raw mut moves,
                    initializer_list_InstructionOperand {
                        __begin_: &[
                            s128_reg.base.base,
                            s128_1.base.base,
                            s128_1.base.base,
                            s128_5.base.base,
                            s128_5.base.base,
                            s128_reg1.base.base,
                            s128_reg1.base.base,
                            f32_reg0.base.base,
                        ] as *const [InstructionOperand; 8]
                            as *const InstructionOperand,
                        __size_: 8,
                    },
                );
                let _moves_5 = rt::guard(&raw mut moves);
                RunTest(
                    ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
            }
            // Cycle with a stack-to-stack move and a wider-to-narrower FP move.
            {
                let mut moves = rt::room!(vector_InstructionOperand);
                vector_InstructionOperand::ctor(
                    &raw mut moves,
                    initializer_list_InstructionOperand {
                        __begin_: &[
                            s128_reg.base.base,
                            s128_1.base.base,
                            s128_1.base.base,
                            s128_5.base.base,
                            s128_5.base.base,
                            f32_reg1.base.base,
                            f32_reg1.base.base,
                            s128_reg.base.base,
                        ] as *const [InstructionOperand; 8]
                            as *const InstructionOperand,
                        __size_: 8,
                    },
                );
                let _moves_6 = rt::guard(&raw mut moves);
                RunTest(
                    ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
            }
            // A 2-move cycle between mixed-width FP operands must not use AssembleSwap.
            {
                let f64_slot = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kFloat64, 1);
                let mut moves = rt::room!(vector_InstructionOperand);
                vector_InstructionOperand::ctor(
                    &raw mut moves,
                    initializer_list_InstructionOperand {
                        __begin_: &[s128_reg.base.base, f64_slot.base.base, f64_slot.base.base, s128_reg.base.base]
                            as *const [InstructionOperand; 4]
                            as *const InstructionOperand,
                        __size_: 4,
                    },
                );
                let _moves_7 = rt::guard(&raw mut moves);
                RunTest(
                    ParallelMoveCreator::Create_vector_InstructionOperand_ref(&raw mut pmc, &raw const moves),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
            }
        }
    }
}

pub static GapResolverTest_ComplexParallelMoves_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GapResolverTest_ComplexParallelMoves_Test_test_info_() {
    *GapResolverTest_ComplexParallelMoves_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ecf);
        string::ctor_0(t_1.p(), c"GapResolverTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ComplexParallelMoves".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    630,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                630,
            ),
            unique_ptr_9ecf::release({
                *t_4.p() = make_unique_3467();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GapResolverTest_ComplexParallelMoves_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTest_FuzzResolver_Test {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapResolverTest_FuzzResolver_Test_vtable {
    pub destroy: unsafe fn(*mut GapResolverTest_FuzzResolver_Test),
    pub delete: unsafe fn(*mut GapResolverTest_FuzzResolver_Test),
    pub SetUp: unsafe fn(*mut GapResolverTest_FuzzResolver_Test),
    pub TearDown: unsafe fn(*mut GapResolverTest_FuzzResolver_Test),
    pub TestBody: unsafe fn(*mut GapResolverTest_FuzzResolver_Test),
    pub Setup: unsafe fn(*mut GapResolverTest_FuzzResolver_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GapResolverTest_FuzzResolver_Test_VTABLE: rt::Const<
    (rt::VTable<GapResolverTest_FuzzResolver_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GapResolverTest_FuzzResolver_Test_vtable {
        destroy: GapResolverTest_FuzzResolver_Test::dtor,
        delete: |p0| unsafe {
            GapResolverTest_FuzzResolver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GapResolverTest_FuzzResolver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GapResolverTest_FuzzResolver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const GapResolverTest_FuzzResolver_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pmc = ParallelMoveCreator::new(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            internal_TestWithIsolate::random_number_generator(this as *const internal_TestWithIsolate),
        );
        for size in 0..80i32 {
            for _ in 0..50i32 {
                RunTest(
                    ParallelMoveCreator::Create(&raw mut pmc, size),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                );
            }
        }
    }
}

pub static GapResolverTest_FuzzResolver_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GapResolverTest_FuzzResolver_Test_test_info_() {
    *GapResolverTest_FuzzResolver_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_faa0);
        string::ctor_0(t_1.p(), c"GapResolverTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzResolver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    734,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                734,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/gap-resolver-unittest.cc".as_ptr(),
                734,
            ),
            unique_ptr_faa0::release({
                *t_4.p() = make_unique_9bb7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GapResolverTest_FuzzResolver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone); }
}
