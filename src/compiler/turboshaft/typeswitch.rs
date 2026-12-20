// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typeswitch.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::pair::{pair, pair_bool_V_BigInt, pair_bool_V_Smi, pair_bool_V_String_, pair_bool_V_Undefined};
use crate::lib::initializer_list::initializer_list;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_map::{SmallMap_map_i32_Block_ptr_8_equal_key, SmallMap_map_i32_Block_ptr_8_equal_key_iterator};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_c6a5, ReducerBase};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, OptionalV, V, V_Number, WordWithBits};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::MaybeObject;
use crate::test_::unittests::copies::src::base::template_meta_programming::list::{
    contains_v_list_Object_Object, contains_v_list_Object_Smi,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_VariableReducer;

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
pub struct AssemblerWrapper_Assembler_VariableReducer_ref {
    pub assembler_: *mut Assembler_VariableReducer,
    pub factory_: *mut Factory,
}

impl AssemblerWrapper_Assembler_VariableReducer_ref {
    #[inline]
    pub unsafe fn new(assembler: *mut Assembler_VariableReducer, factory: *mut Factory) -> Self {
        Self { assembler_: assembler, factory_: factory }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut Assembler_VariableReducer { (*this).assembler_ }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { (*this).factory_ }
}

/// MatchState provides caching for relevant information for MatchCase
/// implementations and can be extended to communicate information between cases
/// if that turns out to be useful.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchState {
    pub value_: V<HeapObject>,
    pub map_: OptionalV<Map>,
    pub instance_type_: OptionalV<WordWithBits<32>>,
}

impl MatchState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value_: V::<HeapObject>::new(),
            map_: OptionalV::<Map>::new(),
            instance_type_: OptionalV::<WordWithBits<32>>::new(),
        }
    }

    #[inline]
    pub unsafe fn FromValue_V_HeapObject(value: V<HeapObject>) -> Self { Self::new_V_HeapObject(value) }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> V<HeapObject> { (*this).value_ }

    #[inline]
    pub unsafe fn map_Assembler_VariableReducer_ref(
        this: *mut Self,
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
    ) -> V<Map> {
        if !(*this).map_.base.has_value() {
            (*this).map_ = OptionalV::<Map>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_LoadMapField_V_Object_SharedFlag_0c2d5(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, V::<Object>::new_T::<HeapObject>((*this).value_), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        }
        (*this).map_.value()
    }

    #[inline]
    pub unsafe fn new_V_HeapObject(value: V<HeapObject>) -> Self {
        Self { value_: value, map_: OptionalV::<Map>::new(), instance_type_: OptionalV::<WordWithBits<32>>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCase_HeapNumber {
    pub _empty: u8,
}

impl MatchCase_HeapNumber {
    #[inline]
    pub unsafe fn Match_0c4e(
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
        state: *mut MatchState,
        target: *mut Block,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_868b5(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9de71(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, V::<MaybeObject>::new_T::<Map>(MatchState::map_Assembler_VariableReducer_ref(state, Asm)), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_HeapConstant_T_2471_3477d::<Map>(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, FactoryBase::<Factory>::internal_heap_number_map_285fb(AssemblerWrapper_Assembler_VariableReducer_ref::factory(Asm) as *mut FactoryBase<Factory>)))), target, branch_hint::kNone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCase_String_ {
    pub _empty: u8,
}

impl MatchCase_String_ {
    #[inline]
    pub unsafe fn Match_7ff9(
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
        state: *mut MatchState,
        target: *mut Block,
    ) {
        let is_string =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_IsStringMap_V_HeapObject_74d7a(
                &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                    .base_VariableReducer_c677
                    .base
                    .base
                    .base
                    .base,
                V::<HeapObject>::new_T::<Map>(MatchState::map_Assembler_VariableReducer_ref(state, Asm)),
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_868b5(
            &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                .base_VariableReducer_c677
                .base
                .base
                .base
                .base,
            is_string,
            target,
            branch_hint::kNone,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCase_Undefined {
    pub _empty: u8,
}

impl MatchCase_Undefined {
    #[inline]
    pub unsafe fn Match_7f87(
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
        state: *mut MatchState,
        target: *mut Block,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_868b5(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9de71(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, V::<MaybeObject>::new_T::<HeapObject>(MatchState::value(state)), V::<MaybeObject>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_HeapConstant_T_2471_3477d::<Undefined>(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139(AssemblerWrapper_Assembler_VariableReducer_ref::factory(Asm) as *mut FactoryBase<Factory>)))), target, branch_hint::kNone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCase_BigInt {
    pub _empty: u8,
}

impl MatchCase_BigInt {
    #[inline]
    pub unsafe fn Match_7a2a(
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
        state: *mut MatchState,
        target: *mut Block,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_868b5(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9de71(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, V::<MaybeObject>::new_T::<Map>(MatchState::map_Assembler_VariableReducer_ref(state, Asm)), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_HeapConstant_T_2471_3477d::<Map>(&raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm)).base_VariableReducer_c677.base.base.base.base, FactoryBase::<Factory>::internal_bigint_map_37d76(AssemblerWrapper_Assembler_VariableReducer_ref::factory(Asm) as *mut FactoryBase<Factory>)))), target, branch_hint::kNone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCase_Number {
    pub _empty: u8,
}

impl MatchCase_Number {
    #[inline]
    pub unsafe fn Match_8ca9(
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
        state: *mut MatchState,
        target: *mut Block,
    ) {
        let mut t_1 = rt::room!([i32; 2]);
        *(&raw mut t_1 as *mut i32) = 0;
        MatchCase_HeapNumber::Match_0c4e(Asm, state, target);
        *(&raw mut t_1 as *mut i32).add(1) = 0;
        let unused_ = initializer_list::<i32> { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchBuilder_Assembler_VariableReducer_ref {
    pub assembler_: *mut Assembler_VariableReducer,
    pub data_: *mut PipelineData,
    pub value_: OpIndex,
    pub can_be_smi_: bool,
    pub state_: MatchState,
    pub control_state_: i32,
    pub cases_: SmallMap_map_i32_Block_ptr_8_equal_key,
    pub smi_target_: *mut Block,
    pub exit_block_: *mut Block,
    pub default_block_: *mut Block,
}

impl rt::Destroy for TypeswitchBuilder_Assembler_VariableReducer_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeswitchBuilder_Assembler_VariableReducer_ref) {
        TypeswitchBuilder_Assembler_VariableReducer_ref::dtor(this)
    }
}

impl TypeswitchBuilder_Assembler_VariableReducer_ref {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallMap_map_i32_Block_ptr_8_equal_key::base_dtor_35112(&raw mut (*this).cases_);
    }

    #[inline]
    pub unsafe fn ctor_Object(
        this: *mut Self,
        assembler: *mut Assembler_VariableReducer,
        data: *mut PipelineData,
        value: V<Object>,
    ) {
        (*this).assembler_ = assembler;
        (*this).data_ = data;
        (*this).value_ = value.base;
        (*this).state_ = MatchState::new();
        (*this).control_state_ = Self::kUninitialized;
        SmallMap_map_i32_Block_ptr_8_equal_key::ctor(&raw mut (*this).cases_);
        (*this).smi_target_ = std::ptr::null_mut::<Block>();
        (*this).exit_block_ = std::ptr::null_mut::<Block>();
        (*this).default_block_ = std::ptr::null_mut::<Block>();
        (*this).state_ = MatchState::FromValue_V_HeapObject(V::<HeapObject>::Cast_T::<Object>(value));
        (*this).can_be_smi_ = contains_v_list_Object_Smi || contains_v_list_Object_Object;
    }

    // BeginCase is invoked multiple times by the builder for each case (case_ref
    // here is a unique identification for the specific case). The builder's
    // control_state_ describes what needs to be done for this case.
    //

    #[inline]
    pub unsafe fn BeginCase_V_BigInt(this: *mut Self, case_ref: i32) -> pair_bool_V_BigInt {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                // 1.) ControlState::kCollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                return pair_bool_V_BigInt::__Cr_new_T_T_155_a811d(false, V::<BigInt>::Invalid());
            }
            Self::kEmitBranches => {
                // 2.) ControlState::kEmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut Asm = AssemblerWrapper_Assembler_VariableReducer_ref::new(
                    (*this).assembler_,
                    Isolate::factory(PipelineData::isolate((*this).data_)),
                );
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                MatchCase_BigInt::Match_7a2a(
                    &raw mut Asm,
                    &raw mut (*this).state_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                );
                return pair_bool_V_BigInt::__Cr_new_T_T_155_a811d(false, V::<BigInt>::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_BigInt::__Cr_new_T_T_155_a811d(
                    true,
                    V::<BigInt>::Cast_T::<HeapObject>(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BeginCase_V_Smi(this: *mut Self, case_ref: i32) -> pair_bool_V_Smi {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                // 1.) ControlState::kCollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                if (*this).smi_target_.is_null() {
                    (*this).smi_target_ =
                        *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref);
                }
                return pair_bool_V_Smi::__Cr_new_T_T_155_a811d(false, V::<Smi>::Invalid());
            }
            Self::kEmitBranches => {
                // 2.) ControlState::kEmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                return pair_bool_V_Smi::__Cr_new_T_T_155_a811d(false, V::<Smi>::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_Smi::__Cr_new_T_T_155_a811d(
                    true,
                    V::<Smi>::Cast_T::<HeapObject>(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BeginCase_V_String_(this: *mut Self, case_ref: i32) -> pair_bool_V_String_ {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                // 1.) ControlState::kCollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                return pair_bool_V_String_::__Cr_new_T_T_155_a811d(false, V::<String_>::Invalid());
            }
            Self::kEmitBranches => {
                // 2.) ControlState::kEmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut Asm = AssemblerWrapper_Assembler_VariableReducer_ref::new(
                    (*this).assembler_,
                    Isolate::factory(PipelineData::isolate((*this).data_)),
                );
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                MatchCase_String_::Match_7ff9(
                    &raw mut Asm,
                    &raw mut (*this).state_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                );
                return pair_bool_V_String_::__Cr_new_T_T_155_a811d(false, V::<String_>::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_String_::__Cr_new_T_T_155_a811d(
                    true,
                    V::<String_>::Cast_T::<HeapObject>(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BeginCase_V_Undefined(this: *mut Self, case_ref: i32) -> pair_bool_V_Undefined {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                // 1.) ControlState::kCollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                return pair_bool_V_Undefined::__Cr_new_T_T_155_a811d(false, V::<Undefined>::Invalid());
            }
            Self::kEmitBranches => {
                // 2.) ControlState::kEmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut Asm = AssemblerWrapper_Assembler_VariableReducer_ref::new(
                    (*this).assembler_,
                    Isolate::factory(PipelineData::isolate((*this).data_)),
                );
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                MatchCase_Undefined::Match_7f87(
                    &raw mut Asm,
                    &raw mut (*this).state_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                );
                return pair_bool_V_Undefined::__Cr_new_T_T_155_a811d(false, V::<Undefined>::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_Undefined::__Cr_new_T_T_155_a811d(
                    true,
                    V::<Undefined>::Cast_T::<HeapObject>(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BeginCase_V_Number(this: *mut Self, case_ref: i32) -> pair<bool, V_Number> {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                // 1.) ControlState::kCollectCases: We add this case into the internal
                // array of cases and allocate an entry block for that case, which will
                // be used as the jump target and which will contain the CASE's
                // implementation.
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                if (*this).smi_target_.is_null() {
                    (*this).smi_target_ =
                        *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref);
                }
                return pair::<bool, V_Number>::__Cr_new_T_T_155_a811d(false, V_Number::Invalid());
            }
            Self::kEmitBranches => {
                // 2.) ControlState::kEmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let mut Asm = AssemblerWrapper_Assembler_VariableReducer_ref::new(
                    (*this).assembler_,
                    Isolate::factory(PipelineData::isolate((*this).data_)),
                );
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                MatchCase_Number::Match_8ca9(
                    &raw mut Asm,
                    &raw mut (*this).state_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                );
                return pair::<bool, V_Number>::__Cr_new_T_T_155_a811d(false, V_Number::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair::<bool, V_Number>::__Cr_new_T_T_155_a811d(
                    true,
                    V_Number::Cast_T::<HeapObject>(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// BeginDefault is invoked similarly to BeginCase but for the DEFAULT label.
    #[inline]
    pub unsafe fn BeginDefault(this: *mut Self) -> bool {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                (*this).default_block_ = Assembler_VariableReducer::NewBlock((*this).assembler_);
                return false;
            }
            Self::kEmitBranches => {
                // Nothing to do here, the goto is emitted by NextState.
                return false;
            }
            Self::kEmitCases => {
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*this).default_block_,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"DEFAULT of TYPESWITCH is unreachable");
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// EndCase is invoked for a CASE when we have emitted that case's code and if
    /// the case is not terminated unconditionally, we set control flow to continue
    /// after the TYPESWITCH.
    #[inline]
    pub unsafe fn EndCase(this: *mut Self, case_ref: i32) {
        if !Assembler_VariableReducer::generating_unreachable_operations((*this).assembler_) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
                &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                (*this).exit_block_,
            );
        }
    }

    /// EndDefault is invoked similarly to EndCase but for the DEFAULT label.
    #[inline]
    pub unsafe fn EndDefault(this: *mut Self) {
        if !Assembler_VariableReducer::generating_unreachable_operations((*this).assembler_) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
                &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                (*this).exit_block_,
            );
        }
    }

    #[inline]
    pub unsafe fn NextState(this: *mut Self) -> bool {
        (*this).control_state_ = (*this).control_state_.wrapping_add(1);
        match (*this).control_state_ {
            Self::kUninitialized => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => return true,
            Self::kEmitBranches => {
                (*this).exit_block_ = Assembler_VariableReducer::NewBlock((*this).assembler_);
                // We explicitly handle smi case here if applicable.
                if (*this).can_be_smi_ {
                    if (*this).smi_target_.is_null() {
                        rt::check!(!(*this).default_block_.is_null(), V8_Fatal, c"default_block_");
                        (*this).smi_target_ = (*this).default_block_;
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_868b5(&raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_IsSmi_V_Object_69dc4(&raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base, V::<Object>::new_OpIndex((*this).value_)), (*this).smi_target_, branch_hint::kNone);
                }
                return true;
            }
            Self::kEmitCases => {
                // Now we are emitting the code for the cases. Before the first case,
                // though, we emit a jump to the default block, so that we jump to that
                // for all types that are not handled. If the implementation didn't
                // provide a default block, we assume that it's unreachable.
                if !Assembler_VariableReducer::generating_unreachable_operations((*this).assembler_) {
                    if !(*this).default_block_.is_null() {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Goto_Block_ptr_03845(
                            &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                            (*this).default_block_,
                        );
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Unreachable_69d17(
                            &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                        );
                    }
                }
                return true;
            }
            Self::kDone => {
                // We are done emitting cases. Bind the exit block and terminate the
                // loop.
                Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*this).exit_block_,
                    SourceLocation::CurrentIfDebug(),
                );
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub type TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = i32;
impl TypeswitchBuilder_Assembler_VariableReducer_ref {
    pub const kUninitialized: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 0;
    pub const kCollectCases: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 1;
    pub const kEmitBranches: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 2;
    pub const kEmitCases: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 3;
    pub const kDone: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 4;
}
