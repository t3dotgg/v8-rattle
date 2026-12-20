// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typeswitch.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::template_meta_programming::list::{contains_v_list_Object_Object, contains_v_list_Object_Smi};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, OptionalV_Map, OptionalV_Word32, V_BigInt, V_HeapObject, V_Map, V_MaybeObject, V_Number, V_Object, V_Smi,
    V_String_, V_Undefined,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_bool_V_BigInt, pair_bool_V_Number, pair_bool_V_Smi, pair_bool_V_String_, pair_bool_V_Undefined,
};
use crate::test_::unittests::copies::src::base::small_map::{
    SmallMap_map_i32_Block_ptr_8_equal_key, SmallMap_map_i32_Block_ptr_8_equal_key_iterator,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_ad9f, Assembler_VariableReducer,
};

// This wrapper allows the use of __ by providing a call operator.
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

// MatchState provides caching for relevant information for MatchCase
// implementations and can be extended to communicate information between cases
// if that turns out to be useful.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchState {
    pub value_: V_HeapObject,
    pub map_: OptionalV_Map,
    pub instance_type_: OptionalV_Word32,
}

impl MatchState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { value_: V_HeapObject::new(), map_: OptionalV_Map::new(), instance_type_: OptionalV_Word32::new() }
    }

    #[inline]
    pub unsafe fn FromValue_V_HeapObject(value: V_HeapObject) -> Self { Self::new_V_HeapObject(value) }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> V_HeapObject { (*this).value_ }

    #[inline]
    pub unsafe fn map_Assembler_VariableReducer_ref(
        this: *mut Self,
        Asm: *mut AssemblerWrapper_Assembler_VariableReducer_ref,
    ) -> V_Map {
        if !(*this).map_.base.has_value() {
            (*this).map_ = OptionalV_Map::new_Map(AssemblerOpInterface_ad9f::LoadMapField(
                &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                    .base_VariableReducer_c677
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_HeapObject((*this).value_),
                SharedFlag::base_new_bool_ref_758fd(false),
            ));
        }
        (*this).map_.value()
    }

    #[inline]
    pub unsafe fn new_V_HeapObject(value: V_HeapObject) -> Self {
        Self { value_: value, map_: OptionalV_Map::new(), instance_type_: OptionalV_Word32::new() }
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
        AssemblerOpInterface_ad9f::GotoIf(
            &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                .base_VariableReducer_c677
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_ad9f::TaggedEqual(
                &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                    .base_VariableReducer_c677
                    .base
                    .base
                    .base
                    .base,
                V_MaybeObject::new_Map(MatchState::map_Assembler_VariableReducer_ref(state, Asm)),
                V_MaybeObject::new_Map(AssemblerOpInterface_ad9f::HeapConstant_Map(
                    &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                        .base_VariableReducer_c677
                        .base
                        .base
                        .base
                        .base,
                    FactoryBase_Factory::heap_number_map(
                        AssemblerWrapper_Assembler_VariableReducer_ref::factory(Asm) as *mut FactoryBase_Factory
                    ),
                )),
            ),
            target,
            branch_hint::kNone,
        );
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
        let is_string = AssemblerOpInterface_ad9f::IsStringMap(
            &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                .base_VariableReducer_c677
                .base
                .base
                .base
                .base,
            V_HeapObject::new_Map(MatchState::map_Assembler_VariableReducer_ref(state, Asm)),
        );
        AssemblerOpInterface_ad9f::GotoIf(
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
        AssemblerOpInterface_ad9f::GotoIf(
            &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                .base_VariableReducer_c677
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_ad9f::TaggedEqual(
                &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                    .base_VariableReducer_c677
                    .base
                    .base
                    .base
                    .base,
                V_MaybeObject::new_HeapObject(MatchState::value(state)),
                V_MaybeObject::new_Undefined(AssemblerOpInterface_ad9f::HeapConstant_Undefined(
                    &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                        .base_VariableReducer_c677
                        .base
                        .base
                        .base
                        .base,
                    FactoryBase_Factory::undefined_value(
                        AssemblerWrapper_Assembler_VariableReducer_ref::factory(Asm) as *mut FactoryBase_Factory
                    ),
                )),
            ),
            target,
            branch_hint::kNone,
        );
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
        AssemblerOpInterface_ad9f::GotoIf(
            &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                .base_VariableReducer_c677
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_ad9f::TaggedEqual(
                &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                    .base_VariableReducer_c677
                    .base
                    .base
                    .base
                    .base,
                V_MaybeObject::new_Map(MatchState::map_Assembler_VariableReducer_ref(state, Asm)),
                V_MaybeObject::new_Map(AssemblerOpInterface_ad9f::HeapConstant_Map(
                    &raw mut (*AssemblerWrapper_Assembler_VariableReducer_ref::call(Asm))
                        .base_VariableReducer_c677
                        .base
                        .base
                        .base
                        .base,
                    FactoryBase_Factory::bigint_map(
                        AssemblerWrapper_Assembler_VariableReducer_ref::factory(Asm) as *mut FactoryBase_Factory
                    ),
                )),
            ),
            target,
            branch_hint::kNone,
        );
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
        let unused_ = initializer_list_i32 { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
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
    pub unsafe fn dtor(this: *mut Self) { SmallMap_map_i32_Block_ptr_8_equal_key::dtor(&raw mut (*this).cases_); }
}

pub type TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = i32;
impl TypeswitchBuilder_Assembler_VariableReducer_ref {
    pub const kUninitialized: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 0;
    pub const kCollectCases: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 1;
    pub const kEmitBranches: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 2;
    pub const kEmitCases: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 3;
    pub const kDone: TypeswitchBuilder_Assembler_VariableReducer_ref_ControlState = 4;

    #[inline]
    pub unsafe fn ctor_Object(
        this: *mut Self,
        assembler: *mut Assembler_VariableReducer,
        data: *mut PipelineData,
        value: V_Object,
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
        (*this).state_ = MatchState::FromValue_V_HeapObject(V_HeapObject::Cast_Object(value));
        (*this).can_be_smi_ = contains_v_list_Object_Smi || contains_v_list_Object_Object;
    }

    #[inline]
    pub unsafe fn BeginCase_V_BigInt(this: *mut Self, case_ref: i32) -> pair_bool_V_BigInt {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                return pair_bool_V_BigInt::new_bool_V_BigInt_0(false, V_BigInt::Invalid());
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
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                );
                return pair_bool_V_BigInt::new_bool_V_BigInt_0(false, V_BigInt::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_BigInt::new_bool_V_BigInt_0(
                    true,
                    V_BigInt::Cast_HeapObject(MatchState::value(&raw mut (*this).state_)),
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
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                if (*this).smi_target_.is_null() {
                    (*this).smi_target_ =
                        *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref);
                }
                return pair_bool_V_Smi::new_bool_V_Smi_0(false, V_Smi::Invalid());
            }
            Self::kEmitBranches => {
                // 2.) ControlState::kEmitBranches: Now we need to emit the check for
                // this CASE's type and emit the conditional jump to the CASE's block
                // allocated in 1. We use the respective MatchCase specialization for
                // that.
                let Asm = AssemblerWrapper_Assembler_VariableReducer_ref::new(
                    (*this).assembler_,
                    Isolate::factory(PipelineData::isolate((*this).data_)),
                );
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                return pair_bool_V_Smi::new_bool_V_Smi_0(false, V_Smi::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_Smi::new_bool_V_Smi_0(
                    true,
                    V_Smi::Cast_HeapObject(MatchState::value(&raw mut (*this).state_)),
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
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                return pair_bool_V_String_::new_bool_V_String__0(false, V_String_::Invalid());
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
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                );
                return pair_bool_V_String_::new_bool_V_String__0(false, V_String_::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_String_::new_bool_V_String__0(
                    true,
                    V_String_::Cast_HeapObject(MatchState::value(&raw mut (*this).state_)),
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
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                return pair_bool_V_Undefined::new_bool_V_Undefined_0(false, V_Undefined::Invalid());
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
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                );
                return pair_bool_V_Undefined::new_bool_V_Undefined_0(false, V_Undefined::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_Undefined::new_bool_V_Undefined_0(
                    true,
                    V_Undefined::Cast_HeapObject(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BeginCase_V_Number(this: *mut Self, case_ref: i32) -> pair_bool_V_Number {
        match (*this).control_state_ {
            Self::kUninitialized | Self::kDone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kCollectCases => {
                *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref) =
                    Assembler_VariableReducer::NewBlock((*this).assembler_);
                if (*this).smi_target_.is_null() {
                    (*this).smi_target_ =
                        *SmallMap_map_i32_Block_ptr_8_equal_key::op_index(&raw mut (*this).cases_, &raw const case_ref);
                }
                return pair_bool_V_Number::new_bool_V_Number_0(false, V_Number::Invalid());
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
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                );
                return pair_bool_V_Number::new_bool_V_Number_0(false, V_Number::Invalid());
            }
            Self::kEmitCases => {
                // 3.) Now emit all cases in order. We bind the block allocated in 1
                // and we return `true`, such that we will enter the loop guarded by
                // this `BeginCase` where the CASE's handling is emitted.
                let it = SmallMap_map_i32_Block_ptr_8_equal_key::find(&raw mut (*this).cases_, &raw const case_ref);
                let bound = Assembler_VariableReducer::Bind(
                    (*this).assembler_,
                    (*SmallMap_map_i32_Block_ptr_8_equal_key_iterator::op_arrow(&raw const it)).second,
                    SourceLocation::CurrentIfDebug(),
                );
                if !bound {
                    rt::fatal!(V8_Fatal, c"CASE of TYPESWITCH is unreachable");
                }
                return pair_bool_V_Number::new_bool_V_Number_0(
                    true,
                    V_Number::Cast_HeapObject(MatchState::value(&raw mut (*this).state_)),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // BeginDefault is invoked similarly to BeginCase but for the DEFAULT label.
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

    // EndCase is invoked for a CASE when we have emitted that case's code and if
    // the case is not terminated unconditionally, we set control flow to continue
    // after the TYPESWITCH.
    #[inline]
    pub unsafe fn EndCase(this: *mut Self, case_ref: i32) {
        if !Assembler_VariableReducer::generating_unreachable_operations((*this).assembler_) {
            AssemblerOpInterface_ad9f::Goto(
                &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                (*this).exit_block_,
            );
        }
    }

    // EndDefault is invoked similarly to EndCase but for the DEFAULT label.
    #[inline]
    pub unsafe fn EndDefault(this: *mut Self) {
        if !Assembler_VariableReducer::generating_unreachable_operations((*this).assembler_) {
            AssemblerOpInterface_ad9f::Goto(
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
                    AssemblerOpInterface_ad9f::GotoIf(
                        &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                        AssemblerOpInterface_ad9f::IsSmi(
                            &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                            V_Object::new_OpIndex((*this).value_),
                        ),
                        (*this).smi_target_,
                        branch_hint::kNone,
                    );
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
                        AssemblerOpInterface_ad9f::Goto(
                            &raw mut (*(*this).assembler_).base_VariableReducer_c677.base.base.base.base,
                            (*this).default_block_,
                        );
                    } else {
                        AssemblerOpInterface_ad9f::Unreachable(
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
