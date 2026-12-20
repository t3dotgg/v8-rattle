// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typeswitch.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::utility::{PairBoolSmi, pair};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check_2, fatal, unreachable};
use crate::src::base::small_map::{SmallMapBlock, SmallMapIteratorI32Less};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitterVariableReducer, ReducerBase};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V, VNumber, WordWithBits};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::UnionHeapObject;
use crate::test_::unittests::copies::src::base::template_meta_programming::list::{CONTAINS_V_OBJECT, CONTAINS_V_SMI};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;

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
    pub assembler: *mut AssemblerVariableReducer,
    pub factory: *mut Factory,
}

impl AssemblerWrapper {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerVariableReducer, factory: *mut Factory) -> Self {
        Self { assembler, factory }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut AssemblerVariableReducer { (*this).assembler }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { (*this).factory }
}

/// MatchState provides caching for relevant information for MatchCase
/// implementations and can be extended to communicate information between cases
/// if that turns out to be useful.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchState {
    pub value: V<HeapObject>,
    pub map: OptionalV<Map>,
    pub instance_type: OptionalV<WordWithBits<32>>,
}

impl MatchState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: V::<HeapObject>::new(),
            map: OptionalV::<Map>::new(),
            instance_type: OptionalV::<WordWithBits<32>>::new(),
        }
    }

    #[inline]
    pub unsafe fn from_value(value: V<HeapObject>) -> Self { Self::with_value(value) }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> V<HeapObject> { (*this).value }

    #[inline]
    pub unsafe fn map(this: *mut Self, asm: *mut AssemblerWrapper) -> V<Map> {
        if !(*this).map.base.has_value() {
            (*this).map = OptionalV::<Map>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::load_map_field(
                    &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    V::<Object>::from_v_heap_object((*this).value),
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            );
        }
        (*this).map.value()
    }

    #[inline]
    pub unsafe fn with_value(value: V<HeapObject>) -> Self {
        Self { value, map: OptionalV::<Map>::new(), instance_type: OptionalV::<WordWithBits<32>>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseHeapNumber {
    pub _empty: u8,
}

impl MatchCaseHeapNumber {
    #[inline]
    pub unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto_if_word32(
            &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tagged_equal(
                &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionHeapObject>::from_v_map(MatchState::map(state, asm)),
                V::<UnionHeapObject>::from_v_map(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant::<Map, (), (), ()>(
                        &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        FactoryBase::<Factory>::heap_number_map(
                            AssemblerWrapper::factory(asm) as *mut FactoryBase<Factory>
                        ),
                    ),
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
    pub unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        let is_string = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::is_string_map(
            &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<HeapObject>::from_v_map(MatchState::map(state, asm)),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto_if_word32(
            &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            is_string,
            target,
            BranchHint::None,
        );
    }
}

pub trait Match: Sized {
    unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block);
}

impl Match for MatchCaseString {
    #[inline(always)]
    unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        MatchCaseString::match_(asm, state, target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseUndefined {
    pub _empty: u8,
}

impl MatchCaseUndefined {
    #[inline]
    pub unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto_if_word32(
            &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tagged_equal(
                &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionHeapObject>::from_v_heap_object(MatchState::value(state)),
                V::<UnionHeapObject>::from_v_undefined(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant::<
                        Undefined,
                        (),
                        (),
                        (),
                    >(
                        &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        FactoryBase::<Factory>::undefined_value(
                            AssemblerWrapper::factory(asm) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
            ),
            target,
            BranchHint::None,
        );
    }
}

impl Match for MatchCaseUndefined {
    #[inline(always)]
    unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        MatchCaseUndefined::match_(asm, state, target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseBigInt {
    pub _empty: u8,
}

impl MatchCaseBigInt {
    #[inline]
    pub unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto_if_word32(
            &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::tagged_equal(
                &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                V::<UnionHeapObject>::from_v_map(MatchState::map(state, asm)),
                V::<UnionHeapObject>::from_v_map(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant::<Map, (), (), ()>(
                        &raw mut (*AssemblerWrapper::call(asm)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                        FactoryBase::<Factory>::bigint_map::<Isolate>(
                            AssemblerWrapper::factory(asm) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
            ),
            target,
            BranchHint::None,
        );
    }
}

impl Match for MatchCaseBigInt {
    #[inline(always)]
    unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        MatchCaseBigInt::match_(asm, state, target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCaseNumber {
    pub _empty: u8,
}

impl MatchCaseNumber {
    #[inline]
    pub unsafe fn match_(asm: *mut AssemblerWrapper, state: *mut MatchState, target: *mut Block) {
        let mut t = rt::room!([i32; 2]);
        *(&raw mut t as *mut i32) = 0;
        MatchCaseHeapNumber::match_(asm, state, target);
        *(&raw mut t as *mut i32).add(1) = 0;
        let unused_ = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchBuilder {
    pub assembler: *mut AssemblerVariableReducer,
    pub data: *mut PipelineData,
    pub value: OpIndex,
    pub can_be_smi: bool,
    pub state: MatchState,
    pub control_state: i32,
    pub cases: SmallMapBlock,
    pub smi_target: *mut Block,
    pub exit_block: *mut Block,
    pub default_block: *mut Block,
}

impl TypeswitchBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SmallMapBlock::destroy(&raw mut (*this).cases); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        assembler: *mut AssemblerVariableReducer,
        data: *mut PipelineData,
        value: V<Object>,
    ) {
        (*this).assembler = assembler;
        (*this).data = data;
        (*this).value = value.base;
        (*this).state = MatchState::new();
        (*this).control_state = TypeswitchBuilderControlState::Uninitialized as i32;
        SmallMapBlock::construct(&raw mut (*this).cases);
        (*this).smi_target = std::ptr::null_mut::<Block>();
        (*this).exit_block = std::ptr::null_mut::<Block>();
        (*this).default_block = std::ptr::null_mut::<Block>();
        (*this).state = MatchState::from_value(V::<HeapObject>::cast::<Object>(value));
        (*this).can_be_smi = CONTAINS_V_SMI || CONTAINS_V_OBJECT;
    }

    // begin_case is invoked multiple times by the builder for each case (case_ref
    // here is a unique identification for the specific case). The builder's
    // control_state describes what needs to be done for this case.
    //

    #[inline]
    pub unsafe fn begin_case<T: Copy, U: Copy>(this: *mut Self, case_ref: i32) -> pair<bool, V<T>>
    where
        U: Match,
    {
        match (*this).control_state {
            0 /* kUninitialized */ | 4 /* kDone */ => {
                unreachable!();
            }
            1 /* kCollectCases */ => {
                // 1.) ControlState::CollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMapBlock::index(&raw mut (*this).cases, &raw const case_ref) = AssemblerVariableReducer::new_block((*this).assembler);
                return pair::with_u1(false, V::<T>::invalid());
            }
            2 /* kEmitBranches */ => {
                // 2.) ControlState::EmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut asm = AssemblerWrapper::new((*this).assembler, Isolate::factory(PipelineData::isolate((*this).data)));
                let it = SmallMapBlock::find_i32(&raw mut (*this).cases, &raw const case_ref);
                <U as Match>::match_(&raw mut asm, &raw mut (*this).state, (*SmallMapIteratorI32Less::arrow(&raw const it)).second);
                return pair::with_u1(false, V::<T>::invalid());
            }
            3 /* kEmitCases */ => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `begin_case` where the CASE's handling is emitted.
                let it = SmallMapBlock::find_i32(&raw mut (*this).cases, &raw const case_ref);
                let bound = AssemblerVariableReducer::bind((*this).assembler, (*SmallMapIteratorI32Less::arrow(&raw const it)).second);
                if !bound {
                    fatal!(c"CASE of TYPESWITCH is unreachable");
                }
                return pair::with_u1(true, V::<T>::cast::<HeapObject>(MatchState::value(&raw mut (*this).state)));
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn begin_case_smi(this: *mut Self, case_ref: i32) -> PairBoolSmi {
        match (*this).control_state {
            0 /* kUninitialized */ | 4 /* kDone */ => {
                unreachable!();
            }
            1 /* kCollectCases */ => {
                // 1.) ControlState::CollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMapBlock::index(&raw mut (*this).cases, &raw const case_ref) = AssemblerVariableReducer::new_block((*this).assembler);
                if (*this).smi_target.is_null() {
                    (*this).smi_target = *SmallMapBlock::index(&raw mut (*this).cases, &raw const case_ref);
                }
                return PairBoolSmi::with_u1(false, V::<Smi>::invalid());
            }
            2 /* kEmitBranches */ => {
                // 2.) ControlState::EmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                SmallMapBlock::find_i32(&raw mut (*this).cases, &raw const case_ref);
                return PairBoolSmi::with_u1(false, V::<Smi>::invalid());
            }
            3 /* kEmitCases */ => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `begin_case` where the CASE's handling is emitted.
                let it = SmallMapBlock::find_i32(&raw mut (*this).cases, &raw const case_ref);
                let bound = AssemblerVariableReducer::bind((*this).assembler, (*SmallMapIteratorI32Less::arrow(&raw const it)).second);
                if !bound {
                    fatal!(c"CASE of TYPESWITCH is unreachable");
                }
                return PairBoolSmi::with_u1(true, V::<Smi>::cast::<HeapObject>(MatchState::value(&raw mut (*this).state)));
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn begin_case_number(this: *mut Self, case_ref: i32) -> pair<bool, VNumber> {
        match (*this).control_state {
            0 /* kUninitialized */ | 4 /* kDone */ => {
                unreachable!();
            }
            1 /* kCollectCases */ => {
                // 1.) ControlState::CollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMapBlock::index(&raw mut (*this).cases, &raw const case_ref) = AssemblerVariableReducer::new_block((*this).assembler);
                if (*this).smi_target.is_null() {
                    (*this).smi_target = *SmallMapBlock::index(&raw mut (*this).cases, &raw const case_ref);
                }
                return pair::with_u1(false, VNumber::invalid());
            }
            2 /* kEmitBranches */ => {
                // 2.) ControlState::EmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut asm = AssemblerWrapper::new((*this).assembler, Isolate::factory(PipelineData::isolate((*this).data)));
                let it = SmallMapBlock::find_i32(&raw mut (*this).cases, &raw const case_ref);
                MatchCaseNumber::match_(&raw mut asm, &raw mut (*this).state, (*SmallMapIteratorI32Less::arrow(&raw const it)).second);
                return pair::with_u1(false, VNumber::invalid());
            }
            3 /* kEmitCases */ => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `begin_case` where the CASE's handling is emitted.
                let it = SmallMapBlock::find_i32(&raw mut (*this).cases, &raw const case_ref);
                let bound = AssemblerVariableReducer::bind((*this).assembler, (*SmallMapIteratorI32Less::arrow(&raw const it)).second);
                if !bound {
                    fatal!(c"CASE of TYPESWITCH is unreachable");
                }
                return pair::with_u1(true, VNumber::cast::<HeapObject>(MatchState::value(&raw mut (*this).state)));
            }
            _ => {}
        }
        unreachable!()
    }

    /// begin_default is invoked similarly to begin_case but for the DEFAULT label.
    #[inline]
    pub unsafe fn begin_default(this: *mut Self) -> bool {
        match (*this).control_state {
            0 /* kUninitialized */ | 4 /* kDone */ => {
                unreachable!();
            }
            1 /* kCollectCases */ => {
                (*this).default_block = AssemblerVariableReducer::new_block((*this).assembler);
                return false;
            }
            2 /* kEmitBranches */ => {
                // Nothing to do here, the goto is emitted by next_state.
                return false;
            }
            3 /* kEmitCases */ => {
                let bound = AssemblerVariableReducer::bind((*this).assembler, (*this).default_block);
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
    pub unsafe fn end_case(this: *mut Self, case_ref: i32) {
        if !AssemblerVariableReducer::generating_unreachable_operations((*this).assembler) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
                &raw mut (*(*this).assembler).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                (*this).exit_block,
            );
        }
    }

    /// end_default is invoked similarly to end_case but for the DEFAULT label.
    #[inline]
    pub unsafe fn end_default(this: *mut Self) {
        if !AssemblerVariableReducer::generating_unreachable_operations((*this).assembler) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(
                &raw mut (*(*this).assembler).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                (*this).exit_block,
            );
        }
    }

    #[inline]
    pub unsafe fn next_state(this: *mut Self) -> bool {
        (*this).control_state = (*this).control_state.wrapping_add(1);
        match (*this).control_state {
            0 /* kUninitialized */ => {
                unreachable!();
            }
            1 /* kCollectCases */ => return true,
            2 /* kEmitBranches */ => {
                (*this).exit_block = AssemblerVariableReducer::new_block((*this).assembler);
                // We explicitly handle smi case here if applicable.
                if (*this).can_be_smi {
                    if (*this).smi_target.is_null() {
                        check_2!((*this).default_block, c"default_block_");
                        (*this).smi_target = (*this).default_block;
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto_if_word32(&raw mut (*(*this).assembler).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::is_smi(&raw mut (*(*this).assembler).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, V::<Object>::from_op_index((*this).value)), (*this).smi_target, BranchHint::None);
                }
                return true;
            }
            3 /* kEmitCases */ => {
                // Now we are emitting the code for the cases. Before the first case,
                // though, we emit a jump to the default block, so that we jump to that
                // for all types that are not handled. If the implementation didn't
                // provide a default block, we assume that it's unreachable.
                if !AssemblerVariableReducer::generating_unreachable_operations((*this).assembler) {
                    if !(*this).default_block.is_null() {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::goto(&raw mut (*(*this).assembler).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>, (*this).default_block);
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::unreachable(&raw mut (*(*this).assembler).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>);
                    }
                }
                return true;
            }
            4 /* kDone */ => {
                // We are done emitting cases. Bind the exit block and terminate the
                // loop.
                AssemblerVariableReducer::bind((*this).assembler, (*this).exit_block);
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

impl rt::Destroy for TypeswitchBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeswitchBuilder) { TypeswitchBuilder::destroy(this) }
}
