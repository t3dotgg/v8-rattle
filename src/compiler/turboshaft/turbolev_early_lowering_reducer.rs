// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-early-lowering-reducer-inl.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_pair_u32_u32};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_ConstOrV_Smi_Tagged_Smi};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::bit_field::{
    BitField_bool_24_1, BitField_bool_2_1_u8, BitField_bool_3_1_u8, BitField_i32_10_20, base_kShift_f0bc7,
};
use crate::src::base::small_vector::SmallVector_OpIndex_32;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, branch_hint, kTaggedAligned};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{DescriptorArrayRef, InternalizedStringRef, MapRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_728f, ConditionWithHint,
    GraphEmitter_dc6c, ReducerBase, ScopedVar, ScopedVar_Word32_7dd6, Var, Var_Word32_dc81, kUnknown,
    turboshaft_Label_12b82, turboshaft_Label_6dde7, turboshaft_LoopLabel_9a313,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Word32_u32, ConstOrV_Word64_usize, EagerFrameState, LazyFrameState, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, string_comparison_op_kind};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_ArrayIsArray_Arguments, runtime_HasInPrototypeChain_Arguments, runtime_TransitionElementsKind_Arguments,
    runtime_TryMigrateInstance_Arguments,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_44b5;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::lib::tuple::{
    get_0_bool_V_Map_1102, get_1_bool_V_Boolean, get_1_bool_V_InternalizedString, get_1_bool_V_Map_1102,
    get_1_bool_V_Object, get_1_bool_V_Smi,
};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::IsSimpleMapChangeTransition;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    InstanceType, UniqueMapOfInstanceType, UniqueMapRangeOfInstanceTypeRange, kIsNotInternalizedMask, kIsNotStringMask,
    kThinStringTagBit,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{Representation, property_location};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::root_index;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevEarlyLoweringReducer_bb5c {
    pub base: SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducer_44b5>>,
    pub isolate_: *mut Isolate,
    pub local_isolate_: *mut LocalIsolate,
    pub broker_: *mut JSHeapBroker,
    pub factory_: *mut LocalFactory,
}

impl TurbolevEarlyLoweringReducer_bb5c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOptimizationReducer::<MachineOptimizationReducer<VariableReducer_44b5>>::turboshaft_ctor_41348(
            this as *mut SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducer_44b5>>,
        );
        (*this).isolate_ = PipelineData::isolate(Assembler_728f::data(Self::Asm(this)));
        (*this).local_isolate_ = Isolate::AsLocalIsolate((*this).isolate_);
        (*this).broker_ = PipelineData::broker(Assembler_728f::data(Self::Asm(this)));
        (*this).factory_ = LocalIsolate::factory((*this).local_isolate_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOptimizationReducer::<MachineOptimizationReducer<VariableReducer_44b5>>::turboshaft_dtor_98fd7(
            this as *mut SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducer_44b5>>,
        );
    }

    // This Reducer provides some helpers that are used during
    // TurbolevGraphBuildingPhase to lower some Maglev operators. Depending on
    // what we decide going forward (regarding SimplifiedLowering for instance),
    // we could introduce new Simplified or JS operations instead of using these
    // helpers to lower, and turn the helpers into regular REDUCE methods in the
    // new simplified lowering or in MachineLoweringReducer.

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_728f { (this as *mut u8).sub(32) as *mut Assembler_728f }

    #[inline]
    pub unsafe fn CheckInstanceType(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
        check_smi: bool,
    ) {
        if check_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_638d5(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IsSmi_V_Object_4e0bc(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, input), frame_state, deoptimize_reason::kWrongInstanceType, feedback);
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                input,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        if first_instance_type == last_instance_type {
            let mut root_index = UniqueMapOfInstanceType(first_instance_type);
            if root_index.__Cr_to_bool_const_b2e93() {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_411a1(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::RootEqual(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map), *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut root_index), (*this).isolate_), frame_state, deoptimize_reason::kWrongInstanceType, feedback);
                return;
            }
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadInstanceTypeField_V_Map_e451e(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    map,
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_411a1(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_96e50(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(first_instance_type as u32)), frame_state, deoptimize_reason::kWrongInstanceType, feedback);
        } else {
            let mut map_range = UniqueMapRangeOfInstanceTypeRange(first_instance_type, last_instance_type);
            if map_range.__Cr_to_bool_const_d0cc5() {
                let compressed_map = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_515ec(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_221e3(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Map>(map))));
                let map_check: V<WordWithBits<32>> = if (*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(
                    &raw mut map_range,
                ))
                .first
                    == 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f62d4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(compressed_map), ConstOrV_Word32_u32::new((*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(&raw mut map_range)).second))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f62d4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7891a(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(compressed_map), ConstOrV_Word32_u32::new((*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(&raw mut map_range)).first))), ConstOrV_Word32_u32::new((*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(&raw mut map_range)).second.wrapping_sub((*optional_pair_u32_u32::__Cr_op_arrow_ac7cb(&raw mut map_range)).first)))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_411a1(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, map_check, frame_state, deoptimize_reason::kWrongInstanceType, feedback);
                return;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_411a1(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, Self::CheckInstanceTypeIsInRange(this, map, first_instance_type, last_instance_type), frame_state, deoptimize_reason::kWrongInstanceType, feedback);
        }
    }

    #[inline]
    pub unsafe fn CheckedInternalizedString(
        this: *mut Self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        check_smi: bool,
        feedback: *const FeedbackSource,
    ) -> V<InternalizedString> {
        if check_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_638d5(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IsSmi_V_Object_4e0bc(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object), frame_state, deoptimize_reason::kSmi, feedback);
        }
        rt::local!(done, turboshaft_Label_6dde7<InternalizedString>);
        turboshaft_Label_6dde7::<InternalizedString>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                object,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadInstanceTypeField_V_Map_e451e(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
        // Go to the slow path if this is a non-string, or a non-internalised
        // string.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_7ac1b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_98f33(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kIsNotStringMask | kIsNotInternalizedMask)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Deopt if this isn't a string.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_638d5(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_98f33(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kIsNotStringMask)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    // Deopt if this isn't a thin string.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_411a1(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_98f33(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kThinStringTagBit)), frame_state, deoptimize_reason::kWrongMap, feedback);
                    // Load internalized string from thin string.
                    let intern_string = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<InternalizedString>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object, &AccessBuilder::ForThinStringActual());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<InternalizedString>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<InternalizedString>>::__Cr_new_T_617_7c417(intern_string));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_c2f80(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<InternalizedString>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<InternalizedString>>::__Cr_new_T_617_7c417(V::<InternalizedString>::Cast_T::<Object>(object)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ControlFlowHelper_Bind_Label_InternalizedString(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                SourceLocation::CurrentIfDebug(),
            );
        let result = get_1_bool_V_InternalizedString(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn CheckValueEqualsString(
        this: *mut Self,
        object: V<Object>,
        value: InternalizedStringRef,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) {
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_1ee3b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d3235(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(object), V::<MaybeObject>::new_T::<InternalizedString>(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<InternalizedString>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, InternalizedStringRef::object(&raw const value)))), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_411a1(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ObjectIsString(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object), frame_state, deoptimize_reason::kNotAString, feedback);
                    let is_same_string_bool = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_StringEqual_V_String__V_String__Kind_45d73(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<String_>::Cast_T::<Object>(object), AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<String_>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, Handle::<String_>::new_T_172::<InternalizedString>(InternalizedStringRef::object(&raw const value))), string_comparison_op_kind::kEqual);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_638d5(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::RootEqual(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Boolean>(is_same_string_bool), root_index::kFalseValue, (*this).isolate_), frame_state, deoptimize_reason::kWrongValue, feedback);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn CheckConstructResult(
        this: *mut Self,
        construct_result: V<Object>,
        implicit_receiver: V<Object>,
    ) -> V<Object> {
        // If the result is an object (in the ECMA sense), we should get rid
        // of the receiver and use the result; see ECMA-262 version 5.1
        // section 13.2.2-7 on page 74.
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Object>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::RootEqual(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, construct_result, root_index::kUndefinedValue, (*this).isolate_), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(implicit_receiver));
        // If the result is a smi, it is *not* an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Object>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IsSmi_V_Object_4e0bc(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, construct_result), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(implicit_receiver));
        // Check if the type of the result is not an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Object>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::JSAnyIsNotPrimitive(this, V::<HeapObject>::Cast_T::<Object>(construct_result)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(construct_result));
        // Throw away the result of the constructor invocation and use the
        // implicit receiver as the result.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<
            Object,
        >(
            &raw mut (*Self::Asm(this))
                .base_BlockOriginTrackingReducer_7550
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(implicit_receiver),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_5f792(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn CheckDerivedConstructResult(
        this: *mut Self,
        construct_result: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) {
        // The result of a derived construct should be an object (in the ECMA
        // sense).
        rt::local!(do_throw, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_4949(do_throw, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _do_throw = rt::guard(do_throw);
        rt::local!(end, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_4949(end, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _end = rt::guard(end);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_917ae(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IsSmi_V_Object_4e0bc(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, construct_result), branch_hint::kFalse), do_throw, rt::zeroed!(__Cr_tuple_ae173));
        // Check if the type of the result is not an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_917ae(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::JSAnyIsNotPrimitive(this, V::<HeapObject>::Cast_T::<Object>(construct_result)), branch_hint::kTrue), end, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_06c12(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, do_throw, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_8765c(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, do_throw, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::CallRuntime_a85d(
            &raw mut (*Self::Asm(this))
                .base_BlockOriginTrackingReducer_7550
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
            V::<Context>::new_T::<NativeContext>(native_context),
            &CallDescriptorBuilder_NoArguments { _empty: 0 },
            lazy_deopt_on_throw,
        );
        // ThrowConstructorReturnedNonObject should not return.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Unreachable_4ab94(
            &raw mut (*Self::Asm(this))
                .base_BlockOriginTrackingReducer_7550
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_8765c(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, end, SourceLocation::CurrentIfDebug());
    }

    #[inline]
    pub unsafe fn UpdateJSArrayLength(
        this: *mut Self,
        length_raw: V<WordWithBits<32>>,
        object: V<JSArray>,
        index: V<WordWithBits<32>>,
    ) -> V<Smi> {
        rt::local!(done, turboshaft_Label_6dde7<Smi>);
        turboshaft_Label_6dde7::<Smi>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_7ac1b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_238b8(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index), ConstOrV_Word32_u32::new_Word32(length_raw)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_Label_Smi_Label_Smi_ref_tuple_ConstOrV_Smi_Tagged_Smi_ref_7d93e(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TagSmi_ConstOrV_Word32_u32_44aab(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length_raw))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_c2f80(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let new_length_raw = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_43fe0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index), ConstOrV_Word32_u32::new(1)); // This cannot overflow.
                    let new_length_tagged = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TagSmi_ConstOrV_Word32_u32_44aab(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(new_length_raw));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_2f001(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object.base, new_length_tagged.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedSigned(), kNoWriteBarrier, offset_of!(JSArray, length_) as i32, false, kTrustedPointerNullTag);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_Label_Smi_Label_Smi_ref_tuple_ConstOrV_Smi_Tagged_Smi_ref_7d93e(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref(new_length_tagged));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Smi_Label_Smi_ref_SourceLocation_5684_6fae4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let length_tagged = get_1_bool_V_Smi(&raw mut parts);
        *length_tagged
    }

    #[inline]
    pub unsafe fn TransitionMultipleElementsKind(
        this: *mut Self,
        object: V<Object>,
        map: V<Map>,
        transition_sources: *const ZoneVector<MapRef>,
        transition_target: MapRef,
    ) -> V<Map> {
        rt::local!(end, turboshaft_Label_6dde7<Map>);
        turboshaft_Label_6dde7::<Map>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(
            end,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _end = rt::guard(end);
        Self::TransitionElementsKind(this, object, map, transition_sources, transition_target, end);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<Map>(
            &raw mut (*Self::Asm(this))
                .base_BlockOriginTrackingReducer_7550
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            end,
            &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(map),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Map_Label_Map_ref_SourceLocation_5684_fcd7a(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, end, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Map_1102(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn TransitionElementsKind(
        this: *mut Self,
        object: V<Object>,
        map: V<Map>,
        transition_sources: *const ZoneVector<MapRef>,
        transition_target: MapRef,
        end: *mut turboshaft_Label_6dde7<Map>,
    ) {
        // Turboshaft's TransitionElementsKind operation loads the map everytime, so
        // we don't call it to have a single map load (in practice,
        // LateLoadElimination should probably eliminate the subsequent map loads,
        // but let's not risk it).
        let target_map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<Map>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                MapRef::object(&raw const transition_target),
            );
        for transition_source in rt::values(
            ZoneVector::<MapRef>::begin_const(transition_sources),
            ZoneVector::<MapRef>::end_const(transition_sources),
        ) {
            let is_simple = IsSimpleMapChangeTransition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const transition_target),
            );
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_7ac1b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d3235(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(map), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<Map>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, MapRef::object(&raw const transition_source)))), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        if is_simple {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_StoreField_T_FieldAccess_ref_V_Any_3282_451ef::<Object>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(target_map));
                        } else {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_CallRuntime_TransitionElementsKind_V_Context_Arguments_ref_4065_1a453(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_NoContextConstant_538ac(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base), &runtime_TransitionElementsKind_Arguments { object: V::<HeapObject>::Cast_T::<Object>(object), target_map });
                        }
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<Map>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, end, &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(target_map));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn JSAnyIsNotPrimitive(this: *mut Self, heap_object: V<HeapObject>) -> V<WordWithBits<32>> {
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<HeapObject>(heap_object),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f62d4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(crate::static_roots::NonJsReceiverMapLimit), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_515ec(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_BitcastTaggedToWordPtr_V_Object_f73fb(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map))))))
    }

    #[inline]
    pub unsafe fn HasInPrototypeChain(
        this: *mut Self,
        object: V<Object>,
        target_proto: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Boolean> {
        rt::local!(done, turboshaft_Label_6dde7<Boolean>);
        turboshaft_Label_6dde7::<Boolean>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let true_bool = V::<Boolean>::new_T::<True>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<True>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                FactoryBase::<LocalFactory>::internal_true_value_e5a3a(
                    (*this).factory_ as *mut FactoryBase<LocalFactory>,
                ),
            ),
        );
        let false_bool = V::<Boolean>::new_T::<False>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<False>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                FactoryBase::<LocalFactory>::internal_false_value_edc84(
                    (*this).factory_ as *mut FactoryBase<LocalFactory>,
                ),
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Boolean>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IsSmi_V_Object_4e0bc(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(false_bool));
        rt::local!(loop_, turboshaft_LoopLabel_9a313<Map>);
        turboshaft_LoopLabel_9a313::<Map>::ctor_fc06(loop_, this, SourceLocation::CurrentIfDebug());
        let _loop = rt::guard(loop_);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ControlFlowHelper_Goto_LoopLabel_Map(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, loop_, &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))));
        let mut parts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ControlFlowHelper_BindLoop_LoopLabel_Map(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                loop_,
                SourceLocation::CurrentIfDebug(),
            );
        let run_loop_284 = get_0_bool_V_Map_1102(&raw mut parts);
        let map = get_1_bool_V_Map_1102(&raw mut parts);
        while *run_loop_284 {
            {
                rt::local!(object_is_direct, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_4949(object_is_direct, this, kUnknown, SourceLocation::CurrentIfDebug());
                let _object_is_direct = rt::guard(object_is_direct);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_7ac1b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(Self::CheckInstanceTypeIsInRange(this, *map, instance_types::FIRST_TYPE, instance_types::LAST_SPECIAL_RECEIVER_TYPE), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            rt::local!(call_runtime, turboshaft_Label_12b82);
                            turboshaft_Label_12b82::ctor_4949(
                                call_runtime,
                                this,
                                kUnknown,
                                SourceLocation::CurrentIfDebug(),
                            );
                            let _call_runtime = rt::guard(call_runtime);
                            let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadInstanceTypeField_V_Map_e451e(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, *map);
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_917ae(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_96e50(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::JS_PROXY_TYPE as u32)), branch_hint::kNone), call_runtime, rt::zeroed!(__Cr_tuple_ae173));
                            let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<WordWithBits<32>>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(*map), &AccessBuilder::ForMapBitField());
                            let mask = BitField_bool_2_1_u8::base_kMask_4746c as i32
                                | BitField_bool_3_1_u8::base_kMask_3f4ff as i32;
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_77dd4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_98f33(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield), ConstOrV_Word32_u32::new(mask as u32)), branch_hint::kNone), object_is_direct, rt::zeroed!(__Cr_tuple_ae173));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_06c12(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, call_runtime, rt::zeroed!(__Cr_tuple_ae173));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_8765c(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, call_runtime, SourceLocation::CurrentIfDebug());
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<Boolean>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::CallRuntime_HasInPrototypeChain(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), V::<Context>::new_T::<NativeContext>(native_context), &runtime_HasInPrototypeChain_Arguments { object, prototype: target_proto }, lazy_deopt_on_throw)));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_06c12(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object_is_direct, rt::zeroed!(__Cr_tuple_ae173));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_8765c(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object_is_direct, SourceLocation::CurrentIfDebug());
                let proto = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<HeapObject>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(*map), &AccessBuilder::ForMapPrototype());
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Boolean>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::RootEqual(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(proto), root_index::kNullValue, (*this).isolate_), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(false_bool));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Boolean>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_d3235(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<HeapObject>(proto), V::<MaybeObject>::new_T::<Object>(target_proto)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(true_bool));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ControlFlowHelper_Goto_LoopLabel_Map(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, loop_, &__Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(proto), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ControlFlowHelper_EndLoop_LoopLabel_Map(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                loop_,
            );
            *run_loop_284 = false;
        }
        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_9863c(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Boolean(&raw mut parts_4);
        *result
    }

    #[inline]
    pub unsafe fn MigrateMapIfNeeded(
        this: *mut Self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) -> V<Map> {
        rt::local!(result, ScopedVar<Map, Assembler_728f>);
        ScopedVar::<Map, Assembler_728f>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(result, this, map);
        let _result = rt::guard(result);
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<WordWithBits<32>>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map), &AccessBuilder::ForMapBitField3());
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_7ac1b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_98f33(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(bitfield3), ConstOrV_Word32_u32::new(BitField_bool_24_1::base_kMask_19afd)), branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let object_or_smi = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_CallRuntime_TryMigrateInstance_V_Context_Arguments_ref_4065_6ce7b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_NoContextConstant_538ac(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base), &runtime_TryMigrateInstance_Arguments { heap_object: object });
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_638d5(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ObjectIsSmi_V_Object_81941(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object_or_smi), frame_state, deoptimize_reason::kInstanceMigrationFailed, feedback);
                    // Reload the map since TryMigrateInstance might have changed it.
                    Var::<Map, Assembler_728f>::turboshaft_op_assign_T_66c4d(result as *mut Var<Map, Assembler_728f>, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast_T::<Object>(object_or_smi)), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var::<Map, Assembler_728f>::to_V_Map_Map(result as *const Var<Map, Assembler_728f>)
    }

    #[inline]
    pub unsafe fn ExtendPropertiesBackingStore(
        this: *mut Self,
        old_property_array: V<PropertyArray>,
        object: V<JSObject>,
        old_map: *const MapRef,
        old_length: i32,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) -> V<PropertyArray> {
        let in_object_length = MapRef::GetInObjectProperties(old_map);
        // Find the descriptor index corresponding to the first out-of-object
        // property.
        let descs = MapRef::instance_descriptors(old_map, (*this).broker_);
        let mut first_out_of_object_descriptor = InternalIndex::new(in_object_length as usize);
        let number_of_descriptors = InternalIndex::new(DescriptorArray::number_of_descriptors(
            DescriptorArrayRef::object(&raw const descs).internal_op_arrow_const_e867b().op_arrow(),
        ) as usize);
        let mut i = InternalIndex::new(in_object_length as usize);
        'outer: while i.op_lt(number_of_descriptors) {
            'next: {
                let mut details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, i);
                // Skip over non-field properties.
                if details.location() != property_location::kField {
                    break 'next;
                }
                // Skip over in-object fields.
                // TODO(leszeks): We could make this smarter, like a binary search.
                if details.is_in_object() {
                    break 'next;
                }
                first_out_of_object_descriptor = i;
                break 'outer;
            }
            InternalIndex::op_inc(&raw mut i);
        }
        // Allocate new PropertyArray.
        let new_length = old_length.wrapping_add(JSObject::kFieldsAdded);
        let mut new_property_array = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_34419::<PropertyArray>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IntPtrConstant_isize_3b162(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, PropertyArray::SizeFor(new_length) as isize)), allocation_type::kYoung, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_e97e9::<PropertyArray>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut new_property_array, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<Map>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, FactoryBase::<LocalFactory>::internal_property_array_map_32703((*this).factory_ as *mut FactoryBase<LocalFactory>))));
        // Copy existing properties over.
        let mut descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < old_length {
            let mut details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, descriptor);
            while details.location() != property_location::kField {
                InternalIndex::op_inc(&raw mut descriptor);
                details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, descriptor);
            }
            let repr = details.representation();
            let field_owner_map = MapRef::FindFieldOwner(old_map, (*this).broker_, descriptor);
            CompilationDependencies::DependOnFieldRepresentation(
                JSHeapBroker::dependencies((*this).broker_),
                *old_map,
                field_owner_map,
                descriptor,
                repr,
            );
            let old_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<Object>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<PropertyArray>(old_property_array), &AccessBuilder::ForPropertyArraySlot(i, repr, true));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_e97e9::<PropertyArray>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut new_property_array, &AccessBuilder::ForPropertyArraySlot(i, repr, true), V::<Any>::new_T::<Object>(old_value));
            i = i.wrapping_add(1);
            InternalIndex::op_inc(&raw mut descriptor);
        }
        // Initialize new properties to undefined.
        let undefined =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<Undefined>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                FactoryBase::<LocalFactory>::internal_undefined_value_7d506(
                    (*this).factory_ as *mut FactoryBase<LocalFactory>,
                ),
            );
        for i in 0..JSObject::kFieldsAdded {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_e97e9::<PropertyArray>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut new_property_array, &AccessBuilder::ForPropertyArraySlot(old_length.wrapping_add(i), Representation::Tagged(), true), V::<Any>::new_T::<Undefined>(undefined));
        }
        // Read the hash.
        let mut hash = ScopedVar_Word32_7dd6::new_TurbolevEarlyLoweringReducer_bb5c_ptr(this);
        let _hash = rt::guard(&raw mut hash);
        if old_length == 0 {
            // The object might still have a hash, stored in properties_or_hash. If
            // properties_or_hash is a SMI, then it's the hash. It can also be an
            // empty PropertyArray.
            let hash_obj = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<Object>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<JSObject>(object), &AccessBuilder::ForJSObjectPropertiesOrHash());
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_dc6c>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_936ca(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_7ac1b(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_IsSmi_V_Object_4e0bc(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, hash_obj), branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        Var_Word32_dc81::turboshaft_op_assign_ConstOrV_Word32_u32_f0772(&raw mut hash.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7ca6e(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_UntagSmi_V_Smi_560cd(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(hash_obj))), ConstOrV_Word32_u32::new(base_kShift_f0bc7 as u32))));
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_c2f80(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        Var_Word32_dc81::turboshaft_op_assign_ConstOrV_Word32_u32_f0772(&raw mut hash.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, PropertyArray::kNoHashSentinel)));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_c40a0(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        } else {
            let hash_smi = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_db10b::<Smi>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<PropertyArray>(old_property_array), &AccessBuilder::ForPropertyArrayLengthAndHash());
            Var_Word32_dc81::turboshaft_op_assign_ConstOrV_Word32_u32_f0772(&raw mut hash.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_98f33(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_UntagSmi_V_Smi_560cd(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, hash_smi)), ConstOrV_Word32_u32::new(BitField_i32_10_20::base_kMask_7f76e))));
        }
        // Add the new length and write the length-and-hash field.
        let length_and_hash = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_60dfd(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, Var_Word32_dc81::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_01dbe(&raw const hash.base), ConstOrV_Word32_u32::new(new_length as u32));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_e97e9::<PropertyArray>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, &raw mut new_property_array, &AccessBuilder::ForPropertyArrayLengthAndHash(), V::<Any>::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_TagSmi_ConstOrV_Word32_u32_44aab(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(length_and_hash))));
        let initialized_new_property_array =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::FinishInitialization::<PropertyArray>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut new_property_array,
            );
        // Replace the old property array in {object}.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_StoreField_T_FieldAccess_ref_V_Any_3282_451ef::<JSObject>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, object, &AccessBuilder::ForJSObjectPropertiesOrHash(), V::<Any>::new_T::<PropertyArray>(initialized_new_property_array));
        initialized_new_property_array
    }

    #[inline]
    pub unsafe fn GeneratorStore(
        this: *mut Self,
        context: V<Context>,
        generator: V<JSGeneratorObject>,
        parameters_and_registers: *mut SmallVector_OpIndex_32,
        suspend_id: i32,
        bytecode_offset: i32,
    ) {
        let array =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadTaggedField_V_Object_i32_3274_cda53::<
                FixedArray,
            >(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V::<Object>::new_T::<JSGeneratorObject>(generator),
                offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
            );
        {
            let mut i: i32 = 0;
            while (i as usize) < SmallVector_OpIndex_32::size(parameters_and_registers) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_2f001(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, array.base, *SmallVector_OpIndex_32::op_index(parameters_and_registers, i as usize), LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kFullWriteBarrier, TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(i), false, kTrustedPointerNullTag);
                i = i.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_2f001(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, generator.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_SmiConstant_Tagged_Smi_dd308(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, Smi::FromInt(suspend_id)).base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedSigned(), kNoWriteBarrier, offset_of!(JSGeneratorObject, continuation_) as i32, false, kTrustedPointerNullTag);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_2f001(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, generator.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_SmiConstant_Tagged_Smi_dd308(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, Smi::FromInt(bytecode_offset)).base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedSigned(), kNoWriteBarrier, offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32, false, kTrustedPointerNullTag);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_2f001(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, generator.base, context.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kFullWriteBarrier, offset_of!(JSGeneratorObject, context_) as i32, false, kTrustedPointerNullTag);
    }

    #[inline]
    pub unsafe fn ObjectIsArray(
        this: *mut Self,
        value: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Boolean> {
        rt::local!(done, turboshaft_Label_6dde7<Boolean>);
        turboshaft_Label_6dde7::<Boolean>::ctor_TurbolevEarlyLoweringReducer_bb5c_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let true_bool = V::<Boolean>::new_T::<True>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<True>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                FactoryBase::<LocalFactory>::internal_true_value_e5a3a(
                    (*this).factory_ as *mut FactoryBase<LocalFactory>,
                ),
            ),
        );
        let false_bool = V::<Boolean>::new_T::<False>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_HeapConstant_T_2471_efe4f::<False>(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                FactoryBase::<LocalFactory>::internal_false_value_edc84(
                    (*this).factory_ as *mut FactoryBase<LocalFactory>,
                ),
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Boolean>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ObjectIsSmi_V_Object_81941(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, value), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(false_bool));
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadMapField_V_Object_SharedFlag_77825(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                value,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadInstanceTypeField_V_Map_e451e(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
        // Check if {value} is a JSArray
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_86687::<Boolean>(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_96e50(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::JS_ARRAY_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(true_bool));
        // Check if {value} is not a JSProxy
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::ControlFlowHelper_GotoIfNot_Label_Boolean(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_96e50(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::JS_PROXY_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(false_bool));
        // {value} is a JSProxy, let the %ArrayIsArray runtime function dea with it.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_6bfd9::<
            Boolean,
        >(
            &raw mut (*Self::Asm(this))
                .base_BlockOriginTrackingReducer_7550
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_7c417(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::CallRuntime_ArrayIsArray(
                    &raw mut (*Self::Asm(this))
                        .base_BlockOriginTrackingReducer_7550
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state),
                    V::<Context>::new_T::<NativeContext>(native_context),
                    &runtime_ArrayIsArray_Arguments { input: value },
                    lazy_deopt_on_throw,
                ),
            ),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_9863c(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Boolean(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn CheckInstanceTypeIsInRange(
        this: *mut Self,
        map: V<Map>,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
    ) -> V<WordWithBits<32>> {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_LoadInstanceTypeField_V_Map_e451e(
                &raw mut (*Self::Asm(this))
                    .base_BlockOriginTrackingReducer_7550
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
        if first_instance_type == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f62d4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(last_instance_type as u32))
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f62d4(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7891a(&raw mut (*Self::Asm(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(first_instance_type as u32))), ConstOrV_Word32_u32::new((last_instance_type as u32).wrapping_sub(first_instance_type as u32)))
        }
    }
}
