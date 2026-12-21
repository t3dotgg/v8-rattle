// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typeswitch.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::utility::pair;
use crate::src::base::logging::{check_2, fatal, unreachable};
use crate::src::base::small_map::SmallMapBlock;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{AssemblerData, AssemblerOpInterfaceVariableReducer};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V, Word32};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Number;
use crate::test_::unittests::copies::src::base::template_meta_programming::list::{CONTAINS_V_OBJECT, CONTAINS_V_SMI};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use rt::{Place as _, Ptr, Text as _};

// This file provides the implementation for the TYPESWITCH construct, which
// allows dispatching over different object types
//
// Example:
//
//   V<Object> obj = ...
//   TYPESWITCH(obj) {
//     CASE(V<Number>, num): { ... use num ... }
//     CASE(V<BigInt>, bi):  { ... use bi  ... }
//     CASE(V<String>, str): { ... use str ... }
//     CASE(V<Union<Undefined, Symbol>>, u_or_s): {
//       ... use u_or_s ...
//     }
//     DEFAULT: {
//       ... remaining cases ...
//     }
//   }
//
// The behavior closely follows the semantics of Torque's typeswitch. This means
// that all cases are tested in sequence of definition, such that in this
// particular example, code is generated that first checks if obj is a Number
// (see below for some details on this works exactly) and executes that case's
// code if successful, otherwise proceeds with checking for BigInt. Note that
// CASEs are terminated implicitly, so there is neither a fallthrough, nor a
// need for some sort of break, but when control flow reaches the end of a CASE
// block, execution continues after the TYPESWITCH.
//
// The sequential order of cases also means that later cases might be hidden by
// previous cases. For example adding a CASE(V<Smi>, smi) at the end of the
// TYPESWITCH above, that case would be unreachable because every Smi would be
// matched by the Number-case already. CASEs that are entirely unreachable will
// report an error as this is never intended. However, some cases can be
// unreachable for specific object types, e.g. when adding a CASE(V<Object>, o)
// at the very end. While the above handles types would not reach this case,
// this is exaplicitly allowed as a "all others"-case.
//
// Notice, that the switch has to be exhaustive and all unhandled cases will
// lead to an Unreachable trigger. You can use a DEFAULT label to (not) handle
// the rest of the possibilities.
//
// Now for the actual matching: As checking for different object types is most
// efficient using different means (e.g. checking the map, comparing instance
// type ranges, comparing for root constants, ...), the logic to check for a
// specific type needs to be provided explicitly, by specializing the
// MatchCase<> template defined below. The specialization needs to provide an
// implementation of this function
//
//   template <typename AssemblerT>
//   static void Match(AssemblerT& Asm, MatchState& state, Block* target) {
//     ...
//   }
//
// where Turboshaft graphs can be defined in the usual way using the
// assembler's functions (the Asm argument allows the use of the usual __) and
// you need to emit the code to check for the respective type and jump to the
// target block, if the object is of that type. The MatchState arguments
// provides accessed to (cached) data, e.g. value, map or instance_type. Notice,
// that the value() is already known to be a HeapObject, as the Smi case is
// handled separately. MatchState is also a means to communicate information
// between cases, when this is beneficial to emit better code (e.g. if specific
// instance types are already checked), but this is currently not used.
//
// It is possible to define cases for Union types and for a Union<T1, T2>, the
// TYPESWITCH logic will automatically invoke MatchCase<T1> and MatchCase<T2> in
// order to check for the respective types. If there is a more efficient way to
// check for the combined type, consider providing a specialization for
// MatchCase<Union<T1, T2>>.

/// This wrapper allows the use of __ by providing a call operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerWrapper {
    pub assembler: Ptr<AssemblerVariableReducer>,
    pub factory: Ptr<Factory>,
}

impl AssemblerWrapper {
    #[inline]
    pub unsafe fn new(assembler: Ptr<AssemblerVariableReducer>, factory: Ptr<Factory>) -> Self {
        Self { assembler, factory }
    }

    #[inline]
    pub unsafe fn call(&self) -> Ptr<AssemblerVariableReducer> { self.assembler }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.factory }
}

/// MatchState provides caching for relevant information for MatchCase
/// implementations and can be extended to communicate information between cases
/// if that turns out to be useful.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchState {
    pub value: V<HeapObject>,
    pub map: OptionalV<Map>,
    pub instance_type: OptionalV<Word32>,
}

impl MatchState {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: V::new(), map: OptionalV::new(), instance_type: OptionalV::new() } }

    #[inline]
    pub unsafe fn from_value(value: V<HeapObject>) -> Self { Self::with_value(value) }

    #[inline]
    pub unsafe fn value(&self) -> V<HeapObject> { self.value }

    #[inline]
    pub unsafe fn map(&self, asm: Ptr<AssemblerWrapper>) -> V<Map> {
        if !self.map.has_value() {
            self.m().map = OptionalV::from_v(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .load_map_field(V::from_v_heap_object(self.value), SharedFlag::new(false)),
            );
        }
        self.map.value()
    }

    #[inline]
    pub unsafe fn with_value(value: V<HeapObject>) -> Self {
        Self { value, map: OptionalV::new(), instance_type: OptionalV::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseHeapNumber {
    pub _empty: u8,
}

impl MatchCaseHeapNumber {
    #[inline]
    pub unsafe fn match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto_if_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).tagged_equal(
                V::from_v_map(state.map(asm)),
                V::from_v_map(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .heap_constant(asm.factory().heap_number_map()),
                ),
            ),
            target,
            BranchHint::None,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseString {
    pub _empty: u8,
}

impl MatchCaseString {
    #[inline]
    pub unsafe fn match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) {
        let is_string = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .is_string_map(V::from_v_map(state.map(asm)));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto_if_word32(
            is_string,
            target,
            BranchHint::None,
        );
    }
}

rt::forward!(MatchCaseString as Match: match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) = Self::match_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseUndefined {
    pub _empty: u8,
}

impl MatchCaseUndefined {
    #[inline]
    pub unsafe fn match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto_if_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).tagged_equal(
                V::from_v_heap_object(state.value()),
                V::from_v_undefined(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .heap_constant(asm.factory().undefined_value()),
                ),
            ),
            target,
            BranchHint::None,
        );
    }
}

rt::forward!(MatchCaseUndefined as Match: match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) = Self::match_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseBigInt {
    pub _empty: u8,
}

impl MatchCaseBigInt {
    #[inline]
    pub unsafe fn match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto_if_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).tagged_equal(
                V::from_v_map(state.map(asm)),
                V::from_v_map(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .heap_constant(asm.factory().bigint_map()),
                ),
            ),
            target,
            BranchHint::None,
        );
    }
}

rt::forward!(MatchCaseBigInt as Match: match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) = Self::match_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseUnion {
    pub _empty: u8,
}

impl MatchCaseUnion {
    #[inline]
    pub unsafe fn match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>) {
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = 0;
        MatchCaseHeapNumber::match_(asm, state, target);
        *t.p().cast::<i32>().add(1).m() = 0;
        initializer_list::<i32>::of(t.p().raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchBuilder {
    pub assembler: Ptr<AssemblerVariableReducer>,
    pub data: Ptr<PipelineData>,
    pub value: OpIndex,
    pub can_be_smi: bool,
    pub state: MatchState,
    pub control_state: i32,
    pub cases: SmallMapBlock,
    pub smi_target: Ptr<Block>,
    pub exit_block: Ptr<Block>,
    pub default_block: Ptr<Block>,
}

impl TypeswitchBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.cases.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        assembler: Ptr<AssemblerVariableReducer>,
        data: Ptr<PipelineData>,
        value: V<Object>,
    ) {
        self.m().assembler = assembler;
        self.m().data = data;
        self.m().value = value.base;
        self.m().state = MatchState::new();
        self.m().control_state = TypeswitchBuilderControlState::Uninitialized as i32;
        self.cases.construct();
        self.m().smi_target = Ptr::null();
        self.m().exit_block = Ptr::null();
        self.m().default_block = Ptr::null();
        self.m().state = MatchState::from_value(V::cast(value));
        self.m().can_be_smi = CONTAINS_V_SMI || CONTAINS_V_OBJECT;
    }

    // begin_case is invoked multiple times by the builder for each case (case_ref
    // here is a unique identification for the specific case). The builder's
    // control_state describes what needs to be done for this case.

    #[inline]
    pub unsafe fn begin_case<T: Copy, U: Copy>(&self, case_ref: i32) -> pair<bool, V<T>>
    where
        U: Match,
    {
        match TypeswitchBuilderControlState::try_from_raw(self.control_state) {
            Some(TypeswitchBuilderControlState::Uninitialized | TypeswitchBuilderControlState::Done) => {
                unreachable!();
            }
            Some(TypeswitchBuilderControlState::CollectCases) => {
                // 1.) ControlState::CollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                // DCHECK(!base::contains(cases, case_ref));
                *self.cases.index(case_ref.p()).m() = self.assembler.new_block();
                return pair::with_u1(false, V::<T>::invalid());
            }
            Some(TypeswitchBuilderControlState::EmitBranches) => {
                // 2.) ControlState::EmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut asm = AssemblerWrapper::new(self.assembler, self.data.isolate().factory());
                let it = self.cases.find(case_ref.p());
                // DCHECK_NE(it, cases.end());
                <U as Match>::match_(asm.p(), self.state.p(), it.second);
                return pair::with_u1(false, V::<T>::invalid());
            }
            Some(TypeswitchBuilderControlState::EmitCases) => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `begin_case` where the CASE's handling is emitted.
                let it = self.cases.find(case_ref.p());
                // DCHECK_NE(it, cases.end());
                let bound = self.assembler.bind(it.second);
                if !bound {
                    fatal!(c"CASE of TYPESWITCH is unreachable");
                }
                return pair::with_u1(true, V::<T>::cast(self.state.value()));
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn begin_case_smi(&self, case_ref: i32) -> pair<bool, V<Smi>> {
        match TypeswitchBuilderControlState::try_from_raw(self.control_state) {
            Some(TypeswitchBuilderControlState::Uninitialized | TypeswitchBuilderControlState::Done) => {
                unreachable!();
            }
            Some(TypeswitchBuilderControlState::CollectCases) => {
                // 1.) ControlState::CollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                // DCHECK(!base::contains(cases, case_ref));
                *self.cases.index(case_ref.p()).m() = self.assembler.new_block();
                if self.smi_target.is_null() {
                    self.m().smi_target = *self.cases.index(case_ref.p());
                }
                return pair::with_u1(false, V::<Smi>::invalid());
            }
            Some(TypeswitchBuilderControlState::EmitBranches) => {
                // 2.) ControlState::EmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                self.cases.find(case_ref.p());
                // DCHECK_NE(it, cases.end());
                return pair::with_u1(false, V::<Smi>::invalid());
            }
            Some(TypeswitchBuilderControlState::EmitCases) => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `begin_case` where the CASE's handling is emitted.
                let it = self.cases.find(case_ref.p());
                // DCHECK_NE(it, cases.end());
                let bound = self.assembler.bind(it.arrow().second);
                if !bound {
                    fatal!(c"CASE of TYPESWITCH is unreachable");
                }
                return pair::with_u1(true, V::<Smi>::cast(self.state.value()));
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn begin_case_number(&self, case_ref: i32) -> pair<bool, V<Number>> {
        match TypeswitchBuilderControlState::try_from_raw(self.control_state) {
            Some(TypeswitchBuilderControlState::Uninitialized | TypeswitchBuilderControlState::Done) => {
                unreachable!();
            }
            Some(TypeswitchBuilderControlState::CollectCases) => {
                // 1.) ControlState::CollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                // DCHECK(!base::contains(cases, case_ref));
                *self.cases.index(case_ref.p()).m() = self.assembler.new_block();
                if self.smi_target.is_null() {
                    self.m().smi_target = *self.cases.index(case_ref.p());
                }
                return pair::with_u1(false, V::<Number>::invalid());
            }
            Some(TypeswitchBuilderControlState::EmitBranches) => {
                // 2.) ControlState::EmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut asm = AssemblerWrapper::new(self.assembler, self.data.isolate().factory());
                let it = self.cases.find(case_ref.p());
                // DCHECK_NE(it, cases.end());
                MatchCaseUnion::match_(asm.p(), self.state.p(), it.arrow().second);
                return pair::with_u1(false, V::<Number>::invalid());
            }
            Some(TypeswitchBuilderControlState::EmitCases) => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `begin_case` where the CASE's handling is emitted.
                let it = self.cases.find(case_ref.p());
                // DCHECK_NE(it, cases.end());
                let bound = self.assembler.bind(it.arrow().second);
                if !bound {
                    fatal!(c"CASE of TYPESWITCH is unreachable");
                }
                return pair::with_u1(true, V::<Number>::cast(self.state.value()));
            }
            _ => {}
        }
        unreachable!()
    }

    /// begin_default is invoked similarly to begin_case but for the DEFAULT label.
    #[inline]
    pub unsafe fn begin_default(&self) -> bool {
        match TypeswitchBuilderControlState::try_from_raw(self.control_state) {
            Some(TypeswitchBuilderControlState::Uninitialized | TypeswitchBuilderControlState::Done) => {
                unreachable!();
            }
            Some(TypeswitchBuilderControlState::CollectCases) => {
                // DCHECK_NULL(default_block);
                self.m().default_block = self.assembler.new_block();
                return false;
            }
            Some(TypeswitchBuilderControlState::EmitBranches) => {
                // Nothing to do here, the goto is emitted by next_state.
                return false;
            }
            Some(TypeswitchBuilderControlState::EmitCases) => {
                // DCHECK_NOT_NULL(default_block);
                let bound = self.assembler.bind(self.default_block);
                if !bound {
                    fatal!(c"DEFAULT of TYPESWITCH is unreachable");
                }
                return true;
            }
            _ => {}
        }
        unreachable!()
    }

    /// end_case is invoked for a CASE when we have emitted that case's code and if
    /// the case is not terminated unconditionally, we set control flow to continue
    /// after the TYPESWITCH.
    #[inline]
    pub unsafe fn end_case(&self, case_ref: i32) {
        // DCHECK_NOT_NULL(exit_block);
        if !self.assembler.generating_unreachable_operations() {
            rt::base_after!(self.assembler, AssemblerData, AssemblerOpInterfaceVariableReducer).goto(self.exit_block);
        }
    }

    /// end_default is invoked similarly to end_case but for the DEFAULT label.
    #[inline]
    pub unsafe fn end_default(&self) {
        // DCHECK_NOT_NULL(exit_block);
        if !self.assembler.generating_unreachable_operations() {
            rt::base_after!(self.assembler, AssemblerData, AssemblerOpInterfaceVariableReducer).goto(self.exit_block);
        }
    }

    #[inline]
    pub unsafe fn next_state(&self) -> bool {
        self.m().control_state = self.control_state.wrapping_add(1);
        match TypeswitchBuilderControlState::try_from_raw(self.control_state) {
            Some(TypeswitchBuilderControlState::Uninitialized) => {
                unreachable!();
            }
            Some(TypeswitchBuilderControlState::CollectCases) => return true,
            Some(TypeswitchBuilderControlState::EmitBranches) => {
                // DCHECK_NULL(exit_block);
                self.m().exit_block = self.assembler.new_block();
                // We explicitly handle smi case here if applicable.
                if self.can_be_smi {
                    if self.smi_target.is_null() {
                        check_2!(self.default_block, c"default_block_");
                        self.m().smi_target = self.default_block;
                    }
                    rt::base_after!(self.assembler, AssemblerData, AssemblerOpInterfaceVariableReducer).goto_if_word32(
                        rt::base_after!(self.assembler, AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .is_smi(V::from_op_index(self.value)),
                        self.smi_target,
                        BranchHint::None,
                    );
                }
                return true;
            }
            Some(TypeswitchBuilderControlState::EmitCases) => {
                // Now we are emitting the code for the cases. Before the first case,
                // though, we emit a jump to the default block, so that we jump to that
                // for all types that are not handled. If the implementation didn't
                // provide a default block, we assume that it's unreachable.
                if !self.assembler.generating_unreachable_operations() {
                    if !self.default_block.is_null() {
                        rt::base_after!(self.assembler, AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .goto(self.default_block);
                    } else {
                        rt::base_after!(self.assembler, AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .unreachable();
                    }
                }
                return true;
            }
            Some(TypeswitchBuilderControlState::Done) => {
                // We are done emitting cases. Bind the exit block and terminate the
                // loop.
                self.assembler.bind(self.exit_block);
                return false;
            }
            _ => {}
        }
        unreachable!()
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeswitchBuilderControlState {
    Uninitialized,
    CollectCases,
    EmitBranches,
    EmitCases,
    Done,
}

impl TypeswitchBuilderControlState {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: i32) -> Option<Self> {
        if number < Self::Uninitialized as i32 || number > Self::Done as i32 {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }
}

impl rt::Destroy for TypeswitchBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeswitchBuilder) { TypeswitchBuilder::destroy(&*this) }
}

pub trait Match: Sized {
    unsafe fn match_(asm: Ptr<AssemblerWrapper>, state: Ptr<MatchState>, target: Ptr<Block>);
}
