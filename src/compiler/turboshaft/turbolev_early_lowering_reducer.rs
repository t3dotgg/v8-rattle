// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-early-lowering-reducer-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::tuple;
use crate::src::base::bit_field::{BitField_bool_24_1, BitField_bool_2_1_u8, BitField_bool_3_1_u8, BitField_i32_10_20};
use crate::src::base::small_vector::SmallVector_OpIndex_32;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::common::globals::{allocation_type, branch_hint, kTaggedAligned};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{DescriptorArrayRef, InternalizedStringRef, MapRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_62f8, AssemblerOpInterface_62f8_ControlFlowHelper_IfState, Assembler_728f, ConditionWithHint,
    Label, LabelBase_0, LabelBase_0_Boolean, LabelBase_0_InternalizedString, LabelBase_0_Map, LabelBase_0_Object,
    LabelBase_0_Smi, Label_Boolean, Label_InternalizedString, Label_Map, Label_Object, Label_Smi, LoopLabel_Map,
    ScopedVar_Map_a9dd, ScopedVar_Word32_7dd6, Var_Map_493c, Var_Word32_dc81,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, ConstOrV_Word64_usize, OptionalV_LazyFrameState, V_Any, V_Boolean, V_Context,
    V_EagerFrameState, V_HeapObject, V_InternalizedString, V_JSArray, V_JSGeneratorObject, V_JSObject,
    V_LazyFrameState, V_Map, V_MaybeObject, V_NativeContext, V_Object, V_PropertyArray, V_Smi, V_String_, V_Word32,
};
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, string_comparison_op_kind};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    runtime_ArrayIsArray_Arguments, runtime_HasInPrototypeChain_Arguments, runtime_TransitionElementsKind_Arguments,
    runtime_TryMigrateInstance_Arguments,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer_ea87;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::lib::__optional::optional::{optional_RootIndex, optional_pair_u32_u32};
use crate::src::copies::lib::tuple::{
    get_0_bool_1102, get_0_bool_V_Boolean, get_0_bool_V_InternalizedString, get_0_bool_V_Map_1102, get_0_bool_V_Object,
    get_0_bool_V_Smi, get_1_bool_V_Boolean, get_1_bool_V_InternalizedString, get_1_bool_V_Map_1102,
    get_1_bool_V_Object, get_1_bool_V_Smi, tuple_ConstOrV_Smi_Tagged_Smi, tuple_V_Boolean, tuple_V_InternalizedString,
    tuple_V_Map, tuple_V_Object,
};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_String_;
use crate::src::heap::factory_base::FactoryBase_LocalFactory;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::IsSimpleMapChangeTransition;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::instance_type::{
    FIRST_TYPE, InstanceType, JS_ARRAY_TYPE, JS_PROXY_TYPE, LAST_SPECIAL_RECEIVER_TYPE, UniqueMapOfInstanceType,
    UniqueMapRangeOfInstanceTypeRange, kIsNotInternalizedMask, kIsNotStringMask, kThinStringTagBit,
};
use crate::src::objects::instance_type_checker::kNonJsReceiverMapLimit;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{Representation, property_location};
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::root_index;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::zone::zone_containers::ZoneVector_MapRef;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevEarlyLoweringReducer_bb5c {
    pub base: SimplifiedOptimizationReducer_ea87,
    pub isolate_: *mut Isolate,
    pub local_isolate_: *mut LocalIsolate,
    pub broker_: *mut JSHeapBroker,
    pub factory_: *mut LocalFactory,
}

impl TurbolevEarlyLoweringReducer_bb5c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SimplifiedOptimizationReducer_ea87::ctor(this as *mut SimplifiedOptimizationReducer_ea87);
        (*this).isolate_ = PipelineData::isolate(Assembler_728f::data(Self::Asm(this)));
        (*this).local_isolate_ = Isolate::AsLocalIsolate((*this).isolate_);
        (*this).broker_ = PipelineData::broker(Assembler_728f::data(Self::Asm(this)));
        (*this).factory_ = LocalIsolate::factory((*this).local_isolate_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SimplifiedOptimizationReducer_ea87::dtor(this as *mut SimplifiedOptimizationReducer_ea87);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_728f { (this as *mut u8).sub(32) as *mut Assembler_728f }

    #[inline]
    pub unsafe fn CheckInstanceType(
        this: *mut Self,
        input: V_Object,
        frame_state: V_EagerFrameState,
        feedback: *const FeedbackSource,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
        check_smi: bool,
    ) {
        if check_smi {
            AssemblerOpInterface_62f8::DeoptimizeIf_DeoptimizeReason(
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
                AssemblerOpInterface_62f8::IsSmi(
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
                ),
                frame_state,
                deoptimize_reason::kWrongInstanceType,
                feedback,
            );
        }
        let map = AssemblerOpInterface_62f8::LoadMapField(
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
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        if first_instance_type == last_instance_type {
            let mut root_index = UniqueMapOfInstanceType(first_instance_type);
            if root_index.to_bool() {
                AssemblerOpInterface_62f8::DeoptimizeIfNot_DeoptimizeReason(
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
                    AssemblerOpInterface_62f8::RootEqual(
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
                        V_Object::new_Map(map),
                        *optional_RootIndex::op_deref(&raw mut root_index),
                        (*this).isolate_,
                    ),
                    frame_state,
                    deoptimize_reason::kWrongInstanceType,
                    feedback,
                );
                return;
            }
            let instance_type = AssemblerOpInterface_62f8::LoadInstanceTypeField(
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
            AssemblerOpInterface_62f8::DeoptimizeIfNot_DeoptimizeReason(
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
                AssemblerOpInterface_62f8::Word32Equal(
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
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(first_instance_type as u32),
                ),
                frame_state,
                deoptimize_reason::kWrongInstanceType,
                feedback,
            );
        } else {
            let mut map_range = UniqueMapRangeOfInstanceTypeRange(first_instance_type, last_instance_type);
            if map_range.to_bool() {
                let compressed_map = AssemblerOpInterface_62f8::TruncateWordPtrToWord32(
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
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_62f8::BitcastHeapObjectToWordPtr(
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
                        V_HeapObject::new_Map(map),
                    )),
                );
                let mut map_check = V_Word32::new();
                if (*optional_pair_u32_u32::op_arrow(&raw mut map_range)).first == 0 {
                    map_check = AssemblerOpInterface_62f8::Uint32LessThanOrEqual(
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
                        ConstOrV_Word32_u32::new_Word32(compressed_map),
                        ConstOrV_Word32_u32::new((*optional_pair_u32_u32::op_arrow(&raw mut map_range)).second),
                    );
                } else {
                    map_check = AssemblerOpInterface_62f8::Uint32LessThanOrEqual(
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
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::Word32Sub(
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
                            ConstOrV_Word32_u32::new_Word32(compressed_map),
                            ConstOrV_Word32_u32::new((*optional_pair_u32_u32::op_arrow(&raw mut map_range)).first),
                        )),
                        ConstOrV_Word32_u32::new(
                            (*optional_pair_u32_u32::op_arrow(&raw mut map_range))
                                .second
                                .wrapping_sub((*optional_pair_u32_u32::op_arrow(&raw mut map_range)).first),
                        ),
                    );
                }
                AssemblerOpInterface_62f8::DeoptimizeIfNot_DeoptimizeReason(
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
                    map_check,
                    frame_state,
                    deoptimize_reason::kWrongInstanceType,
                    feedback,
                );
                return;
            }
            AssemblerOpInterface_62f8::DeoptimizeIfNot_DeoptimizeReason(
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
                Self::CheckInstanceTypeIsInRange(this, map, first_instance_type, last_instance_type),
                frame_state,
                deoptimize_reason::kWrongInstanceType,
                feedback,
            );
        }
    }

    #[inline]
    pub unsafe fn CheckedInternalizedString(
        this: *mut Self,
        object: V_Object,
        frame_state: V_EagerFrameState,
        check_smi: bool,
        feedback: *const FeedbackSource,
    ) -> V_InternalizedString {
        if check_smi {
            AssemblerOpInterface_62f8::DeoptimizeIf_DeoptimizeReason(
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
                AssemblerOpInterface_62f8::IsSmi(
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
                ),
                frame_state,
                deoptimize_reason::kSmi,
                feedback,
            );
        }
        rt::large!(done, Label_InternalizedString);
        Label_InternalizedString::ctor_94ad(
            done,
            this,
            LabelBase_0_InternalizedString::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let map = AssemblerOpInterface_62f8::LoadMapField(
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
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let instance_type = AssemblerOpInterface_62f8::LoadInstanceTypeField(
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
            let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIf(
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
                        ConditionWithHint::new(
                            AssemblerOpInterface_62f8::Word32BitwiseAnd(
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
                                ConstOrV_Word32_u32::new_Word32(instance_type),
                                ConstOrV_Word32_u32::new(kIsNotStringMask | kIsNotInternalizedMask),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_62f8::DeoptimizeIf_DeoptimizeReason(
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
                        AssemblerOpInterface_62f8::Word32BitwiseAnd(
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
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(kIsNotStringMask),
                        ),
                        frame_state,
                        deoptimize_reason::kWrongMap,
                        feedback,
                    );
                    // Deopt if this isn't a thin string.
                    AssemblerOpInterface_62f8::DeoptimizeIfNot_DeoptimizeReason(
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
                        AssemblerOpInterface_62f8::Word32BitwiseAnd(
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
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(kThinStringTagBit),
                        ),
                        frame_state,
                        deoptimize_reason::kWrongMap,
                        feedback,
                    );
                    // Load internalized string from thin string.
                    let intern_string = AssemblerOpInterface_62f8::LoadField_InternalizedString(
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
                        &AccessBuilder::ForThinStringActual(),
                    );
                    AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_InternalizedString(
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
                        &tuple_V_InternalizedString::new_V_InternalizedString_ref_0(intern_string),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindElse(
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
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_InternalizedString(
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
                        &tuple_V_InternalizedString::new_V_InternalizedString_0(V_InternalizedString::Cast_Object(
                            object,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label_InternalizedString(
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
        let is_bound_123: *mut bool = get_0_bool_V_InternalizedString(&raw mut parts);
        let result: *mut V_InternalizedString = get_1_bool_V_InternalizedString(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn CheckValueEqualsString(
        this: *mut Self,
        object: V_Object,
        value: InternalizedStringRef,
        frame_state: V_EagerFrameState,
        feedback: *const FeedbackSource,
    ) {
        {
            let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIfNot(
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
                        ConditionWithHint::new(
                            AssemblerOpInterface_62f8::TaggedEqual(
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
                                V_MaybeObject::new_Object(object),
                                V_MaybeObject::new_InternalizedString(
                                    AssemblerOpInterface_62f8::HeapConstant_InternalizedString(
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
                                        InternalizedStringRef::object(&raw const value),
                                    ),
                                ),
                            ),
                            branch_hint::kTrue,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_62f8::DeoptimizeIfNot_DeoptimizeReason(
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
                        AssemblerOpInterface_62f8::ObjectIsString(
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
                        ),
                        frame_state,
                        deoptimize_reason::kNotAString,
                        feedback,
                    );
                    let is_same_string_bool = AssemblerOpInterface_62f8::StringEqual(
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
                        V_String_::Cast_Object(object),
                        AssemblerOpInterface_62f8::HeapConstant_String_(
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
                            Handle_String_::new_InternalizedString(InternalizedStringRef::object(&raw const value)),
                        ),
                        string_comparison_op_kind::kEqual,
                    );
                    AssemblerOpInterface_62f8::DeoptimizeIf_DeoptimizeReason(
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
                        AssemblerOpInterface_62f8::RootEqual(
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
                            V_Object::new_Boolean(is_same_string_bool),
                            root_index::kFalseValue,
                            (*this).isolate_,
                        ),
                        frame_state,
                        deoptimize_reason::kWrongValue,
                        feedback,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn CheckConstructResult(
        this: *mut Self,
        construct_result: V_Object,
        implicit_receiver: V_Object,
    ) -> V_Object {
        // If the result is an object (in the ECMA sense), we should get rid
        // of the receiver and use the result; see ECMA-262 version 5.1
        // section 13.2.2-7 on page 74.
        rt::large!(done, Label_Object);
        Label_Object::ctor_c6f7(done, this, LabelBase_0_Object::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Object(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::RootEqual(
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
                    construct_result,
                    root_index::kUndefinedValue,
                    (*this).isolate_,
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(implicit_receiver),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Object(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::IsSmi(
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
                    construct_result,
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(implicit_receiver),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Object(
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
            ConditionWithHint::new(
                Self::JSAnyIsNotPrimitive(this, V_HeapObject::Cast_Object(construct_result)),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(construct_result),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Object(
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
            &tuple_V_Object::new_V_Object_ref_0(implicit_receiver),
        );
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label_Object(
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
        let is_bound_164: *mut bool = get_0_bool_V_Object(&raw mut parts);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn CheckDerivedConstructResult(
        this: *mut Self,
        construct_result: V_Object,
        frame_state: V_LazyFrameState,
        native_context: V_NativeContext,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        // The result of a derived construct should be an object (in the ECMA
        // sense).
        rt::large!(do_throw, Label);
        Label::ctor_4949(do_throw, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _do_throw = rt::guard(do_throw);
        rt::large!(end, Label);
        Label::ctor_4949(end, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
        let _end = rt::guard(end);
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::IsSmi(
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
                    construct_result,
                ),
                branch_hint::kFalse,
            ),
            do_throw,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label(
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
            ConditionWithHint::new(
                Self::JSAnyIsNotPrimitive(this, V_HeapObject::Cast_Object(construct_result)),
                branch_hint::kTrue,
            ),
            end,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label(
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
            do_throw,
            rt::zeroed!(tuple),
        );
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label(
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
            do_throw,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_185: *mut bool = get_0_bool_1102(&raw mut parts);
        AssemblerOpInterface_62f8::CallRuntime_a85d(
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
            OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
            V_Context::new_NativeContext(native_context),
            &CallDescriptorBuilder_NoArguments { _empty: 0 },
            lazy_deopt_on_throw,
        );
        AssemblerOpInterface_62f8::Unreachable(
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
        let mut parts_2 = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label(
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
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_193: *mut bool = get_0_bool_1102(&raw mut parts_2);
    }

    #[inline]
    pub unsafe fn UpdateJSArrayLength(
        this: *mut Self,
        length_raw: V_Word32,
        object: V_JSArray,
        index: V_Word32,
    ) -> V_Smi {
        rt::large!(done, Label_Smi);
        Label_Smi::ctor_22d0(done, this, LabelBase_0_Smi::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIf(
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
                        ConditionWithHint::new(
                            AssemblerOpInterface_62f8::Uint32LessThan(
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
                                ConstOrV_Word32_u32::new_Word32(index),
                                ConstOrV_Word32_u32::new_Word32(length_raw),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Smi(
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
                        &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_0(AssemblerOpInterface_62f8::TagSmi(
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
                            ConstOrV_Word32_u32::new_Word32(length_raw),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindElse(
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
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let new_length_raw = AssemblerOpInterface_62f8::Word32Add(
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
                        ConstOrV_Word32_u32::new_Word32(index),
                        ConstOrV_Word32_u32::new(1),
                    );
                    let new_length_tagged = AssemblerOpInterface_62f8::TagSmi(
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
                        ConstOrV_Word32_u32::new_Word32(new_length_raw),
                    );
                    AssemblerOpInterface_62f8::Store(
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
                        object.base,
                        new_length_tagged.base,
                        LoadOp_Kind::TaggedBase(),
                        MemoryRepresentation::TaggedSigned(),
                        kNoWriteBarrier,
                        offset_of!(JSArray, length_) as i32,
                        false,
                        kTrustedPointerNullTag,
                    );
                    AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Smi(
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
                        &tuple_ConstOrV_Smi_Tagged_Smi::new_V_Smi_ref_0(new_length_tagged),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label_Smi(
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
        let is_bound_211: *mut bool = get_0_bool_V_Smi(&raw mut parts);
        let length_tagged: *mut V_Smi = get_1_bool_V_Smi(&raw mut parts);
        *length_tagged
    }

    #[inline]
    pub unsafe fn TransitionMultipleElementsKind(
        this: *mut Self,
        object: V_Object,
        map: V_Map,
        transition_sources: *const ZoneVector_MapRef,
        transition_target: MapRef,
    ) -> V_Map {
        rt::large!(end, Label_Map);
        Label_Map::ctor_7253(end, this, LabelBase_0_Map::kUnknown, SourceLocation::CurrentIfDebug());
        let _end = rt::guard(end);
        Self::TransitionElementsKind(this, object, map, transition_sources, transition_target, end);
        AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Map(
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
            &tuple_V_Map::new_V_Map_ref_0(map),
        );
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label_Map(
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
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_224: *mut bool = get_0_bool_V_Map_1102(&raw mut parts);
        let result: *mut V_Map = get_1_bool_V_Map_1102(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn TransitionElementsKind(
        this: *mut Self,
        object: V_Object,
        map: V_Map,
        transition_sources: *const ZoneVector_MapRef,
        transition_target: MapRef,
        end: *mut Label_Map,
    ) {
        // Turboshaft's TransitionElementsKind operation loads the map everytime, so
        // we don't call it to have a single map load (in practice,
        // LateLoadElimination should probably eliminate the subsequent map loads,
        // but let's not risk it).
        let target_map = AssemblerOpInterface_62f8::HeapConstant_Map(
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
            ZoneVector_MapRef::begin_const(transition_sources),
            ZoneVector_MapRef::end_const(transition_sources),
        ) {
            let is_simple = IsSimpleMapChangeTransition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const transition_target),
            );
            {
                let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIf(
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
                            ConditionWithHint::new(
                                AssemblerOpInterface_62f8::TaggedEqual(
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
                                    V_MaybeObject::new_Map(map),
                                    V_MaybeObject::new_Map(AssemblerOpInterface_62f8::HeapConstant_Map(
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
                                        MapRef::object(&raw const transition_source),
                                    )),
                                ),
                                branch_hint::kNone,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        if is_simple {
                            AssemblerOpInterface_62f8::StoreField_Object(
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
                                &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
                                V_Any::new_Map(target_map),
                            );
                        } else {
                            AssemblerOpInterface_62f8::CallRuntime_TransitionElementsKind(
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
                                AssemblerOpInterface_62f8::NoContextConstant(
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
                                ),
                                &runtime_TransitionElementsKind_Arguments {
                                    object: V_HeapObject::Cast_Object(object),
                                    target_map,
                                },
                            );
                        }
                        AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Map(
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
                            &tuple_V_Map::new_V_Map_ref_0(target_map),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn JSAnyIsNotPrimitive(this: *mut Self, heap_object: V_HeapObject) -> V_Word32 {
        let map = AssemblerOpInterface_62f8::LoadMapField(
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
            V_Object::new_HeapObject(heap_object),
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        AssemblerOpInterface_62f8::Uint32LessThanOrEqual(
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
            ConstOrV_Word32_u32::new(kNonJsReceiverMapLimit),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::TruncateWordPtrToWord32(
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
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_62f8::BitcastTaggedToWordPtr(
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
                    V_Object::new_Map(map),
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn HasInPrototypeChain(
        this: *mut Self,
        object: V_Object,
        target_proto: V_Object,
        frame_state: V_LazyFrameState,
        native_context: V_NativeContext,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_Boolean {
        rt::large!(done, Label_Boolean);
        Label_Boolean::ctor_0335(done, this, LabelBase_0_Boolean::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let true_bool = V_Boolean::new_True(AssemblerOpInterface_62f8::HeapConstant_True(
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
            FactoryBase_LocalFactory::true_value((*this).factory_ as *mut FactoryBase_LocalFactory),
        ));
        let false_bool = V_Boolean::new_False(AssemblerOpInterface_62f8::HeapConstant_False(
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
            FactoryBase_LocalFactory::false_value((*this).factory_ as *mut FactoryBase_LocalFactory),
        ));
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Boolean(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::IsSmi(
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
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Boolean::new_V_Boolean_ref_0(false_bool),
        );
        rt::large!(loop_, LoopLabel_Map);
        LoopLabel_Map::ctor_fc06(loop_, this, SourceLocation::CurrentIfDebug());
        let _loop = rt::guard(loop_);
        AssemblerOpInterface_62f8::ControlFlowHelper_Goto_LoopLabel_Map(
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
            &tuple_V_Map::new_V_Map_0(AssemblerOpInterface_62f8::LoadMapField(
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
                SharedFlag::base_new_bool_ref_758fd(false),
            )),
        );
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_BindLoop_LoopLabel_Map(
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
        let run_loop_284: *mut bool = get_0_bool_V_Map_1102(&raw mut parts);
        let map: *mut V_Map = get_1_bool_V_Map_1102(&raw mut parts);
        while *run_loop_284 {
            {
                rt::large!(object_is_direct, Label);
                Label::ctor_4949(object_is_direct, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _object_is_direct = rt::guard(object_is_direct);
                {
                    let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIf(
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
                                ConditionWithHint::new(
                                    Self::CheckInstanceTypeIsInRange(
                                        this,
                                        *map,
                                        FIRST_TYPE,
                                        LAST_SPECIAL_RECEIVER_TYPE,
                                    ),
                                    branch_hint::kFalse,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            rt::large!(call_runtime, Label);
                            Label::ctor_4949(
                                call_runtime,
                                this,
                                LabelBase_0::kUnknown,
                                SourceLocation::CurrentIfDebug(),
                            );
                            let _call_runtime = rt::guard(call_runtime);
                            let instance_type = AssemblerOpInterface_62f8::LoadInstanceTypeField(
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
                                *map,
                            );
                            AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label(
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_62f8::Word32Equal(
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
                                        ConstOrV_Word32_u32::new_Word32(instance_type),
                                        ConstOrV_Word32_u32::new(JS_PROXY_TYPE as u32),
                                    ),
                                    branch_hint::kNone,
                                ),
                                call_runtime,
                                rt::zeroed!(tuple),
                            );
                            let bitfield = AssemblerOpInterface_62f8::LoadField_Word32(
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
                                V_Object::new_Map(*map),
                                &AccessBuilder::ForMapBitField(),
                            );
                            let mask: i32 = BitField_bool_2_1_u8::kMask as i32 | BitField_bool_3_1_u8::kMask as i32;
                            AssemblerOpInterface_62f8::ControlFlowHelper_GotoIfNot_Label(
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_62f8::Word32BitwiseAnd(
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
                                        ConstOrV_Word32_u32::new_Word32(bitfield),
                                        ConstOrV_Word32_u32::new(mask as u32),
                                    ),
                                    branch_hint::kNone,
                                ),
                                object_is_direct,
                                rt::zeroed!(tuple),
                            );
                            AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label(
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
                                call_runtime,
                                rt::zeroed!(tuple),
                            );
                            let mut parts_2 = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label(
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
                                call_runtime,
                                SourceLocation::CurrentIfDebug(),
                            );
                            let is_bound_301: *mut bool = get_0_bool_1102(&raw mut parts_2);
                            AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Boolean(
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
                                &tuple_V_Boolean::new_V_Boolean_0(
                                    AssemblerOpInterface_62f8::CallRuntime_HasInPrototypeChain(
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
                                        OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                                        V_Context::new_NativeContext(native_context),
                                        &runtime_HasInPrototypeChain_Arguments { object, prototype: target_proto },
                                        lazy_deopt_on_throw,
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label(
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
                    object_is_direct,
                    rt::zeroed!(tuple),
                );
                let mut parts_3 = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label(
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
                    object_is_direct,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_309: *mut bool = get_0_bool_1102(&raw mut parts_3);
                let proto = AssemblerOpInterface_62f8::LoadField_HeapObject(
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
                    V_Object::new_Map(*map),
                    &AccessBuilder::ForMapPrototype(),
                );
                AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Boolean(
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
                    ConditionWithHint::new(
                        AssemblerOpInterface_62f8::RootEqual(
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
                            V_Object::new_HeapObject(proto),
                            root_index::kNullValue,
                            (*this).isolate_,
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_V_Boolean::new_V_Boolean_ref_0(false_bool),
                );
                AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Boolean(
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
                    ConditionWithHint::new(
                        AssemblerOpInterface_62f8::TaggedEqual(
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
                            V_MaybeObject::new_HeapObject(proto),
                            V_MaybeObject::new_Object(target_proto),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_V_Boolean::new_V_Boolean_ref_0(true_bool),
                );
                AssemblerOpInterface_62f8::ControlFlowHelper_Goto_LoopLabel_Map(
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
                    &tuple_V_Map::new_V_Map_0(AssemblerOpInterface_62f8::LoadMapField(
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
                        V_Object::new_HeapObject(proto),
                        SharedFlag::base_new_bool_ref_758fd(false),
                    )),
                );
            }
            AssemblerOpInterface_62f8::ControlFlowHelper_EndLoop_LoopLabel_Map(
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
        let mut parts_4 = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label_Boolean(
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
        let is_bound_319: *mut bool = get_0_bool_V_Boolean(&raw mut parts_4);
        let result: *mut V_Boolean = get_1_bool_V_Boolean(&raw mut parts_4);
        *result
    }

    #[inline]
    pub unsafe fn MigrateMapIfNeeded(
        this: *mut Self,
        object: V_HeapObject,
        map: V_Map,
        frame_state: V_EagerFrameState,
        feedback: *const FeedbackSource,
    ) -> V_Map {
        let mut result = rt::room!(ScopedVar_Map_a9dd);
        ScopedVar_Map_a9dd::ctor(&raw mut result, this, map);
        let _result = rt::guard(&raw mut result);
        let bitfield3 = AssemblerOpInterface_62f8::LoadField_Word32(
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
            V_Object::new_Map(map),
            &AccessBuilder::ForMapBitField3(),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIf(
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
                        ConditionWithHint::new(
                            AssemblerOpInterface_62f8::Word32BitwiseAnd(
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
                                ConstOrV_Word32_u32::new_Word32(bitfield3),
                                ConstOrV_Word32_u32::new(BitField_bool_24_1::kMask),
                            ),
                            branch_hint::kFalse,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let object_or_smi = AssemblerOpInterface_62f8::CallRuntime_TryMigrateInstance(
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
                        AssemblerOpInterface_62f8::NoContextConstant(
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
                        ),
                        &runtime_TryMigrateInstance_Arguments { heap_object: object },
                    );
                    AssemblerOpInterface_62f8::DeoptimizeIf_DeoptimizeReason(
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
                        AssemblerOpInterface_62f8::ObjectIsSmi(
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
                            object_or_smi,
                        ),
                        frame_state,
                        deoptimize_reason::kInstanceMigrationFailed,
                        feedback,
                    );
                    // Reload the map since TryMigrateInstance might have changed it.
                    Var_Map_493c::op_assign(
                        &raw mut result.base,
                        AssemblerOpInterface_62f8::LoadMapField(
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
                            V_Object::new_HeapObject(V_HeapObject::Cast_Object(object_or_smi)),
                            SharedFlag::base_new_bool_ref_758fd(false),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Map_493c::to_V_Map_Map(&raw const result.base)
    }

    #[inline]
    pub unsafe fn ExtendPropertiesBackingStore(
        this: *mut Self,
        old_property_array: V_PropertyArray,
        object: V_JSObject,
        old_map: *const MapRef,
        old_length: i32,
        frame_state: V_EagerFrameState,
        feedback: *const FeedbackSource,
    ) -> V_PropertyArray {
        let in_object_length = MapRef::GetInObjectProperties(old_map);
        // Find the descriptor index corresponding to the first out-of-object
        // property.
        let descs = MapRef::instance_descriptors(old_map, (*this).broker_);
        let mut first_out_of_object_descriptor = InternalIndex::new(in_object_length as usize);
        let number_of_descriptors = InternalIndex::new(DescriptorArray::number_of_descriptors(
            DescriptorArrayRef::object(&raw const descs).op_arrow().op_arrow(),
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
        let new_length: i32 = old_length.wrapping_add(JSObject::kFieldsAdded);
        let mut new_property_array = AssemblerOpInterface_62f8::Allocate_PropertyArray(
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
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_62f8::IntPtrConstant(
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
                PropertyArray::SizeFor(new_length) as isize,
            )),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        AssemblerOpInterface_62f8::InitializeField_PropertyArray(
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
            &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            V_Any::new_Map(AssemblerOpInterface_62f8::HeapConstant_Map(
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
                FactoryBase_LocalFactory::property_array_map((*this).factory_ as *mut FactoryBase_LocalFactory),
            )),
        );
        // Copy existing properties over.
        let mut descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < old_length {
            let mut details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, descriptor);
            while details.location() != property_location::kField {
                InternalIndex::op_inc(&raw mut descriptor);
                details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, descriptor);
            }
            let repr: Representation = details.representation();
            let field_owner_map = MapRef::FindFieldOwner(old_map, (*this).broker_, descriptor);
            CompilationDependencies::DependOnFieldRepresentation(
                JSHeapBroker::dependencies((*this).broker_),
                *old_map,
                field_owner_map,
                descriptor,
                repr,
            );
            let old_value = AssemblerOpInterface_62f8::LoadField_Object(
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
                V_Object::new_PropertyArray(old_property_array),
                &AccessBuilder::ForPropertyArraySlot(i, repr, true),
            );
            AssemblerOpInterface_62f8::InitializeField_PropertyArray(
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
                &AccessBuilder::ForPropertyArraySlot(i, repr, true),
                V_Any::new_Object(old_value),
            );
            i = i.wrapping_add(1);
            InternalIndex::op_inc(&raw mut descriptor);
        }
        // Initialize new properties to undefined.
        let undefined = AssemblerOpInterface_62f8::HeapConstant_Undefined(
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
            FactoryBase_LocalFactory::undefined_value((*this).factory_ as *mut FactoryBase_LocalFactory),
        );
        for i in 0..JSObject::kFieldsAdded {
            AssemblerOpInterface_62f8::InitializeField_PropertyArray(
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
                &AccessBuilder::ForPropertyArraySlot(old_length.wrapping_add(i), Representation::Tagged(), true),
                V_Any::new_Undefined(undefined),
            );
        }
        // Read the hash.
        let mut hash = ScopedVar_Word32_7dd6::new_TurbolevEarlyLoweringReducer_bb5c_ptr(this);
        let _hash = rt::guard(&raw mut hash);
        if old_length == 0 {
            // The object might still have a hash, stored in properties_or_hash. If
            // properties_or_hash is a SMI, then it's the hash. It can also be an
            // empty PropertyArray.
            let hash_obj = AssemblerOpInterface_62f8::LoadField_Object(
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
                V_Object::new_JSObject(object),
                &AccessBuilder::ForJSObjectPropertiesOrHash(),
            );
            {
                let mut state = rt::room!(AssemblerOpInterface_62f8_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_62f8::ControlFlowHelper_EndIf(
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
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindIf(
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
                            ConditionWithHint::new(
                                AssemblerOpInterface_62f8::IsSmi(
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
                                    hash_obj,
                                ),
                                branch_hint::kNone,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Var_Word32_dc81::op_assign(
                            &raw mut hash.base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::Word32ShiftLeft(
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
                                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::UntagSmi(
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
                                    V_Smi::Cast_Object(hash_obj),
                                )),
                                ConstOrV_Word32_u32::new(BitField_i32_10_20::kShift as u32),
                            )),
                        );
                    } else if iteration == 1 && {
                        bound = AssemblerOpInterface_62f8::ControlFlowHelper_BindElse(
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
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Var_Word32_dc81::op_assign(
                            &raw mut hash.base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::Word32Constant(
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
                                PropertyArray::kNoHashSentinel,
                            )),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_62f8::ControlFlowHelper_FinishIfBlock(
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
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        } else {
            let hash_smi = AssemblerOpInterface_62f8::LoadField_Smi(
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
                V_Object::new_PropertyArray(old_property_array),
                &AccessBuilder::ForPropertyArrayLengthAndHash(),
            );
            Var_Word32_dc81::op_assign(
                &raw mut hash.base,
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::Word32BitwiseAnd(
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
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::UntagSmi(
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
                        hash_smi,
                    )),
                    ConstOrV_Word32_u32::new(BitField_i32_10_20::kMask),
                )),
            );
        }
        // Add the new length and write the length-and-hash field.
        let length_and_hash = AssemblerOpInterface_62f8::Word32BitwiseOr(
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
            Var_Word32_dc81::to_ConstOrV_Word32_u32_Word32(&raw const hash.base),
            ConstOrV_Word32_u32::new(new_length as u32),
        );
        AssemblerOpInterface_62f8::InitializeField_PropertyArray(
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
            &AccessBuilder::ForPropertyArrayLengthAndHash(),
            V_Any::new_Smi(AssemblerOpInterface_62f8::TagSmi(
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
                ConstOrV_Word32_u32::new_Word32(length_and_hash),
            )),
        );
        let initialized_new_property_array = AssemblerOpInterface_62f8::FinishInitialization_PropertyArray(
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
        AssemblerOpInterface_62f8::StoreField_JSObject(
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
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V_Any::new_PropertyArray(initialized_new_property_array),
        );
        initialized_new_property_array
    }

    #[inline]
    pub unsafe fn GeneratorStore(
        this: *mut Self,
        context: V_Context,
        generator: V_JSGeneratorObject,
        parameters_and_registers: *mut SmallVector_OpIndex_32,
        suspend_id: i32,
        bytecode_offset: i32,
    ) {
        let array = AssemblerOpInterface_62f8::LoadTaggedField_FixedArray(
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
            V_Object::new_JSGeneratorObject(generator),
            offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
        );
        let mut i: i32 = 0;
        while (i as usize) < SmallVector_OpIndex_32::size(parameters_and_registers) {
            AssemblerOpInterface_62f8::Store(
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
                array.base,
                *SmallVector_OpIndex_32::op_index(parameters_and_registers, i as usize),
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::AnyTagged(),
                kFullWriteBarrier,
                TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(i),
                false,
                kTrustedPointerNullTag,
            );
            i = i.wrapping_add(1);
        }
        AssemblerOpInterface_62f8::Store(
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
            generator.base,
            AssemblerOpInterface_62f8::SmiConstant(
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
                Smi::FromInt(suspend_id),
            )
            .base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedSigned(),
            kNoWriteBarrier,
            offset_of!(JSGeneratorObject, continuation_) as i32,
            false,
            kTrustedPointerNullTag,
        );
        AssemblerOpInterface_62f8::Store(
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
            generator.base,
            AssemblerOpInterface_62f8::SmiConstant(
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
                Smi::FromInt(bytecode_offset),
            )
            .base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedSigned(),
            kNoWriteBarrier,
            offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            false,
            kTrustedPointerNullTag,
        );
        AssemblerOpInterface_62f8::Store(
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
            generator.base,
            context.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::AnyTagged(),
            kFullWriteBarrier,
            offset_of!(JSGeneratorObject, context_) as i32,
            false,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn ObjectIsArray(
        this: *mut Self,
        value: V_Object,
        frame_state: V_LazyFrameState,
        native_context: V_NativeContext,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V_Boolean {
        rt::large!(done, Label_Boolean);
        Label_Boolean::ctor_0335(done, this, LabelBase_0_Boolean::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        let true_bool = V_Boolean::new_True(AssemblerOpInterface_62f8::HeapConstant_True(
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
            FactoryBase_LocalFactory::true_value((*this).factory_ as *mut FactoryBase_LocalFactory),
        ));
        let false_bool = V_Boolean::new_False(AssemblerOpInterface_62f8::HeapConstant_False(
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
            FactoryBase_LocalFactory::false_value((*this).factory_ as *mut FactoryBase_LocalFactory),
        ));
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Boolean(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::ObjectIsSmi(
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
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Boolean::new_V_Boolean_ref_0(false_bool),
        );
        let map = AssemblerOpInterface_62f8::LoadMapField(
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
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let instance_type = AssemblerOpInterface_62f8::LoadInstanceTypeField(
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
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIf_Label_Boolean(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::Word32Equal(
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
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(JS_ARRAY_TYPE as u32),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Boolean::new_V_Boolean_ref_0(true_bool),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_GotoIfNot_Label_Boolean(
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
            ConditionWithHint::new(
                AssemblerOpInterface_62f8::Word32Equal(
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
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(JS_PROXY_TYPE as u32),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Boolean::new_V_Boolean_ref_0(false_bool),
        );
        AssemblerOpInterface_62f8::ControlFlowHelper_Goto_Label_Boolean(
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
            &tuple_V_Boolean::new_V_Boolean_0(AssemblerOpInterface_62f8::CallRuntime_ArrayIsArray(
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
                OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                V_Context::new_NativeContext(native_context),
                &runtime_ArrayIsArray_Arguments { input: value },
                lazy_deopt_on_throw,
            )),
        );
        let mut parts = AssemblerOpInterface_62f8::ControlFlowHelper_Bind_Label_Boolean(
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
        let is_bound_502: *mut bool = get_0_bool_V_Boolean(&raw mut parts);
        let result: *mut V_Boolean = get_1_bool_V_Boolean(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn CheckInstanceTypeIsInRange(
        this: *mut Self,
        map: V_Map,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
    ) -> V_Word32 {
        let instance_type = AssemblerOpInterface_62f8::LoadInstanceTypeField(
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
            AssemblerOpInterface_62f8::Uint32LessThanOrEqual(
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
                ConstOrV_Word32_u32::new_Word32(instance_type),
                ConstOrV_Word32_u32::new(last_instance_type as u32),
            )
        } else {
            AssemblerOpInterface_62f8::Uint32LessThanOrEqual(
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
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_62f8::Word32Sub(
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
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(first_instance_type as u32),
                )),
                ConstOrV_Word32_u32::new((last_instance_type as i32).wrapping_sub(first_instance_type as i32) as u32),
            )
        }
    }
}
