// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-call-reducer.cc, src/compiler/js-call-reducer.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_fast_api_calls::{CFunctionInfo, c_type_info_type};
use crate::include::v8_internal::{Is64, kSmiMaxValue};
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_667a0, __Cr_function_fn_a4b11,
    __Cr_function_fn_b4b16, __Cr_function_fn_d0930, __policy_storage,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_function_fn_e5b47};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_ContextRef_0, op_shl_StdoutStream_FeedbackCellRef_0,
    op_shl_StdoutStream_MapRef_0, op_shl_StdoutStream_d009, op_shl_StdoutStream_f868, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_string_0, op_shl_i8_array_ref,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_Node_ptr_cf3d};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_TNode_Number_TNode_Object};
use crate::lib::__vector::vector::{__Cr_vector_Node_ptr_6063a, vector_JsType};
use crate::lib::set::{__Cr_set_Node_ptr_b0570, set_u8};
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple_Effect_ref_Control_ref, tuple_TNode_Number_ref_7f67};
use crate::lib::unordered_set::unordered_set_Node_ptr;
use crate::opaque::SharedFlagTag;
use crate::src::api::api::ApiFunction;
use crate::src::base::bit_field::{BitField_ElementsKind_2_6_u8, BitField_bool_2_1, base_kShift_e82a8};
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::small_vector::{
    base_SmallVector_fb147, base_kInlineSize_b0ac7, base_kInlineSize_d423a, base_kInlineSize_d7631,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tnode::{
    PhiMachineRepresentationOf_Number, PhiMachineRepresentationOf_Object, PhiMachineRepresentationOf_String_,
    SloppyTNode, TNode, TNode_Number, Uint32T, UintPtrT, internal_value_ba666,
};
use crate::src::common::globals::{
    AllocationHint, CollectionKind, ConvertReceiverMode, ExternalArrayType, FUNCTION_SCOPE, IterationKind,
    JSParameterCount, SpeculationMode, allocation_type, argv_mode, branch_hint, collection_kind, convert_receiver_mode,
    create_arguments_type, iteration_kind, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array,
    kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array,
    kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray, kStartAtPrototype,
    silence_nan_mode, speculation_mode, stub_call_mode, typed_array_access_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::{AccessInfoFactory, PropertyAccessInfo};
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, SparseInputMask, branch_semantics};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::fast_api_calls::GetFastApiCallTarget;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{
    CreateGenericLazyDeoptContinuationFrameState, CreateInlinedApiFunctionFrameState,
    CreateJavaScriptBuiltinContinuationFrameState, CreateStubBuiltinContinuationFrameState, FrameStateInfo,
    OutputFrameStateCombine, continuation_frame_state_mode, frame_state_type,
};
use crate::src::compiler::globals::{CallFeedbackRelation, ExternalArrayElementSize, call_feedback_relation};
use crate::src::compiler::graph_assembler::{
    GraphAssembler, GraphAssemblerDynamicLabel, GraphAssemblerLabel_0, GraphAssemblerLabel_1, GraphAssemblerLabel_2,
    GraphAssembler_LoopScope_9, GraphAssembler_LoopScope_9_9, JSGraphAssembler, JSGraphAssembler_CatchScope,
    JSGraphAssembler_IfBuilder0_Boolean, JSGraphAssembler_IfBuilder1, JSGraphAssembler_IfBuilder1_Number_Boolean,
    JSGraphAssembler_IfBuilder1_Number_Word32T,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, CFunctionInfoWithDetails, ContextRef, DescriptorArrayRef, FeedbackCellRef, FixedArrayBaseRef,
    FixedArrayRef, FunctionTemplateInfoRef, HeapObjectRef, JSArrayRef, JSBoundFunctionRef, JSDataViewRef,
    JSFunctionRef, JSObjectRef, MapRef, NameRef, NativeContextRef, ObjectData, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper, SharedFunctionInfoRef, StringRef, access_mode,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_FeedbackCell, MakeRef_SharedFunctionInfo};
use crate::src::compiler::js_operator::{
    CallFrequency, CallParameters, CallParametersOf, ConstructParameters, CreateArgumentsTypeOf,
    CreateArrayIteratorParametersOf, CreateBoundFunctionParametersOf, CreateLiteralParameters, ForInParameters,
    JSCallNodeBase, JSCallOrConstructNode, JSCallWithArrayLikeOrSpreadNode, JSConstructNodeBase, JSCreateClosureNode,
    JSCreateLiteralOpNode, JSForInNextNode, JSOperatorBuilder, ToObjectModeOf, for_in_mode, to_object_mode,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Control, Effect, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::{
    FloatMatcher, HeapObjectMatcher, ValueMatcher, ValueMatcher_Handle_HeapObject_25,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{Operator, op_or};
use crate::src::compiler::processed_feedback::{CallFeedback, ProcessedFeedback};
use crate::src::compiler::simplified_operator::{
    ElementAccess, FastApiCallFunction, FastApiCallNode, FeedbackCellOf, FieldAccess, FieldAccessOf,
    NumberOperationHint, SimplifiedOperatorBuilder, big_int_operation_hint, check_bounds_flag, check_maps_flag,
    number_operation_hint, op_or_CheckBoundsFlag,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccess_iterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::copies::lib::__algorithm::all_of::__Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_b8c58;
use crate::src::copies::lib::tuple::{tie_Effect_Control, tie_TNode_Number_TNode_Object};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::ic::call_optimization::CallOptimization;
use crate::src::numbers::conversions::DoubleToInt32;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::TryCast_d8c6;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, ElementsKindToShiftSize,
    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS,
    FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, GetHoleyElementsKind, GetPackedElementsKind, HOLEY_DOUBLE_ELEMENTS,
    HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsDoubleElementsKind,
    IsHoleyElementsKind, IsRabGsabTypedArrayElementsKind, IsSmiElementsKind, IsSmiOrObjectElementsKind,
    IsTypedArrayElementsKind, LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS,
    PACKED_ELEMENTS, PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS, UnionElementsKindUptoPackedness, UnionElementsKindUptoSize,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::IsClassConstructor;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{InstanceType, IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::intl_objects::{Intl, intl_compare_strings_options};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::{JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSDate, JSDate_FieldIndex, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsSpecialReceiverInstanceType, Object};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String_};
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, kWasmExternRef, kWasmF32, kWasmF64, kWasmI32, kWasmI64,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunctionData, WasmFunctionData, WasmInternalFunction, WasmTrustedInstanceData,
    kMethodWrapperContextSlot,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

// Shorter lambda declarations with less visual clutter.

/// Optional integer positions treat an omitted or known undefined value as 0.
pub unsafe fn GetArgumentOrZeroIfUndefined(
    call: *const JSCallNodeBase<997>,
    index: i32,
    jsgraph: *mut JSGraph,
) -> *mut Node {
    let argument = JSCallOrConstructNode::ArgumentOr(
        call as *const JSCallOrConstructNode,
        index,
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraph::ZeroConstant(jsgraph)),
    )
    .to_Node_ptr();
    if argument == JSGraph::UndefinedConstant(jsgraph).to_Node_ptr() {
        JSGraph::ZeroConstant(jsgraph).to_Node_ptr()
    } else {
        argument
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler {
    pub base: JSGraphAssembler,
    pub dependencies_: *mut CompilationDependencies,
    pub node_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_vtable {
    pub destroy: unsafe fn(*mut JSCallReducerAssembler),
    pub delete: unsafe fn(*mut JSCallReducerAssembler),
    pub simplified: unsafe fn(*mut JSCallReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for JSCallReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducerAssembler) { JSCallReducerAssembler::dtor(this) }
}

pub static JSCallReducerAssembler_VTABLE: rt::Const<(rt::VTable<JSCallReducerAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallReducerAssembler_vtable {
            destroy: JSCallReducerAssembler::dtor,
            delete: |p0| unsafe {
                JSCallReducerAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
        },
    },));

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSGraphAssembler::dtor(this as *mut JSGraphAssembler); }

    pub const kMarkLoopExits: bool = true;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        reducer: *mut JSCallReducer,
        node: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) {
        (*this).base.base.vptr = &raw const JSCallReducerAssembler_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(JSCallReducerAssembler_ctor_Lambda);
            rt::temp!(t_1, __Cr_optional_function_fn_e5b47);
            JSGraphAssembler::ctor(
                this as *mut JSGraphAssembler,
                JSCallReducer::broker(reducer),
                JSCallReducer::JSGraphForGraphAssembler(reducer),
                JSCallReducer::ZoneForGraphAssembler(reducer),
                branch_semantics::kJS,
                {
                    __Cr_optional_function_fn_e5b47::__Cr_ctor_Lambda_0_Lambda_ref_389_fa6bc(t_1.p(), {
                        t_2 = JSCallReducerAssembler_ctor_Lambda { reducer };
                        &raw mut t_2
                    });
                    t_1.live()
                },
                Self::kMarkLoopExits,
            );
        }
        (*this).base.base.vptr = &raw const JSCallReducerAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).dependencies_ = JSCallReducer::dependencies(reducer);
        (*this).node_ = node;
        GraphAssembler::InitializeEffectControl(
            this as *mut GraphAssembler,
            if !effect.is_null() { effect } else { NodeProperties::GetEffectInput(node, 0) },
            if !control.is_null() { control } else { NodeProperties::GetControlInput(node, 0) },
        );
        // Finish initializing the outermost catch scope.
        let has_handler = NodeProperties::IsExceptionalCall(node, &raw mut (*this).base.outermost_handler_);
        JSGraphAssembler_CatchScope::set_has_handler(&raw mut (*this).base.outermost_catch_scope_, has_handler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ctor_Lambda {
    pub reducer: *mut JSCallReducer,
}

impl JSCallReducerAssembler_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) { JSCallReducer::RevisitForGraphAssembler((*this).reducer, n); }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn TargetInput(this: *const Self) -> TNode<Object> {
        JSCallNodeBase::<997>::target(&JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this)))
    }

    #[inline]
    pub unsafe fn ReceiverInputAs<T: Copy>(this: *const Self) -> TNode<T> {
        TNode::<T>::UncheckedCast(
            JSCallNodeBase::<997>::receiver(&JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this)))
                .to_Node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn ReceiverInput(this: *const Self) -> TNode<Object> { Self::ReceiverInputAs::<Object>(this) }

    #[inline]
    pub unsafe fn node_ptr(this: *const Self) -> *mut Node { (*this).node_ }

    #[inline]
    pub unsafe fn NumberInc(this: *mut Self, value: TNode_Number) -> TNode_Number {
        JSGraphAssembler::NumberAdd(
            this as *mut JSGraphAssembler,
            value,
            JSGraphAssembler::OneConstant(this as *mut JSGraphAssembler),
        )
    }

    #[inline]
    pub unsafe fn EnterMachineGraph_UintPtrT_UintPtrT(
        this: *mut Self,
        input: TNode<UintPtrT>,
        use_info: UseInfo,
    ) -> TNode<UintPtrT> {
        GraphAssembler::AddNode_534::<UintPtrT>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<UintPtrT>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn ExitMachineGraph_Number_UintPtrT(
        this: *mut Self,
        input: TNode<UintPtrT>,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<UintPtrT>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::ExitMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    output_representation,
                    output_type,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn MaybeInsertMapChecks(this: *mut Self, inference: *mut MapInference, has_stability_dependency: bool) {
        // TODO(jgruber): Implement MapInference::InsertMapChecks in graph
        // assembler.
        if !has_stability_dependency {
            let mut e = GraphAssembler::effect(this as *const GraphAssembler);
            MapInference::InsertMapChecks(
                inference,
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                &raw mut e,
                GraphAssembler::control(this as *const GraphAssembler),
                Self::feedback(this),
            );
            GraphAssembler::InitializeEffectControl(
                this as *mut GraphAssembler,
                e.base.to_Node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn ConvertHoleToUndefined(this: *mut Self, value: TNode<Object>, kind: ElementsKind) -> TNode<Object> {
        if kind == HOLEY_DOUBLE_ELEMENTS {
            return TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(GraphAssembler::AddNode_534::<
                internal_Union_e13b5<Smi, HeapNumber>,
            >(
                this as *mut GraphAssembler,
                TFGraph::NewNode_Operator_ptr_T_70::<Object>(
                    GraphAssembler::graph(this as *const GraphAssembler),
                    SimplifiedOperatorBuilder::ChangeFloat64OrUndefinedOrHoleToTagged(JSGraphAssembler::simplified(
                        this as *mut JSGraphAssembler,
                    )),
                    value,
                ),
            ));
        }
        JSGraphAssembler::ConvertTaggedHoleToUndefined(this as *mut JSGraphAssembler, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_TryCatchBuilder0 {
    pub gasm_: *mut JSCallReducerAssembler,
    pub try_body_: __Cr_function_fn_d0930,
}

impl rt::Destroy for JSCallReducerAssembler_TryCatchBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducerAssembler_TryCatchBuilder0) {
        JSCallReducerAssembler_TryCatchBuilder0::dtor(this)
    }
}

impl JSCallReducerAssembler_TryCatchBuilder0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_d0930::dtor(&raw mut (*this).try_body_); }

    #[inline]
    pub unsafe fn new(gasm: *mut JSCallReducerAssembler, try_body: *const __Cr_function_fn_d0930) -> Self {
        Self { gasm_: gasm, try_body_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(try_body) }
    }

    #[inline]
    pub unsafe fn Catch(this: *mut Self, catch_body: *const __Cr_function_fn_b4b16) {
        let mut handler_exception = TNode::<Object>::new();
        let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
        let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
        rt::local!(continuation, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(continuation, (*this).gasm_ as *mut GraphAssembler);
        // Try.
        {
            let mut catch_scope = rt::room!(JSGraphAssembler_CatchScope);
            JSGraphAssembler_CatchScope::Inner(
                &raw mut catch_scope,
                GraphAssembler::temp_zone((*this).gasm_ as *const GraphAssembler),
                (*this).gasm_ as *mut JSGraphAssembler,
            );
            let _catch_scope = rt::guard(&raw mut catch_scope);
            __Cr_function_fn_d0930::call(&raw const (*this).try_body_);
            GraphAssembler::Goto((*this).gasm_ as *mut GraphAssembler, continuation);
            JSGraphAssembler_CatchScope::MergeExceptionalPaths(
                &raw mut catch_scope,
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
        }
        // Catch.
        GraphAssembler::InitializeEffectControl(
            (*this).gasm_ as *mut GraphAssembler,
            handler_effect.base.to_Node_ptr(),
            handler_control.base.to_Node_ptr(),
        );
        __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(catch_body, handler_exception);
        GraphAssembler::Goto((*this).gasm_ as *mut GraphAssembler, continuation);
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, continuation);
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn Try(
        ret: *mut JSCallReducerAssembler_TryCatchBuilder0,
        this: *mut Self,
        try_body: *const __Cr_function_fn_d0930,
    ) {
        *ret = JSCallReducerAssembler_TryCatchBuilder0::new(this, try_body);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ForBuilder0 {
    pub gasm_: *mut JSGraphAssembler,
    pub initial_value_: TNode_Number,
    pub cond_: __Cr_function_fn_a4b11,
    pub step_: __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
}

impl rt::Destroy for JSCallReducerAssembler_ForBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducerAssembler_ForBuilder0) { JSCallReducerAssembler_ForBuilder0::dtor(this) }
}

impl JSCallReducerAssembler_ForBuilder0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_dtor_ef514(&raw mut (*this).step_);
        __Cr_function_fn_a4b11::__Cr_dtor_6c112(&raw mut (*this).cond_);
    }

    #[inline]
    pub unsafe fn new(
        gasm: *mut JSGraphAssembler,
        initial_value: TNode_Number,
        cond: *const __Cr_function_fn_a4b11,
        step: *const __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
    ) -> Self {
        Self {
            gasm_: gasm,
            initial_value_: initial_value,
            cond_: __Cr_function_fn_a4b11::__Cr_new_function_fn_ref_47277(cond),
            step_: __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_new_function_fn_ref_2de90(step),
        }
    }

    #[inline]
    pub unsafe fn Do(this: *mut Self, body: *const __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>) {
        rt::local!(loop_exit, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(loop_exit, (*this).gasm_ as *mut GraphAssembler);
        {
            rt::local!(loop_scope, GraphAssembler_LoopScope_9);
            GraphAssembler_LoopScope_9::ctor(loop_scope, (*this).gasm_ as *mut GraphAssembler);
            let _loop_scope = rt::guard(loop_scope);
            let loop_header = GraphAssembler_LoopScope_9::loop_header_label(loop_scope);
            rt::local!(loop_body, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(loop_body, (*this).gasm_ as *mut GraphAssembler);
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).gasm_ as *mut GraphAssembler,
                loop_header,
                (*this).initial_value_,
            );
            GraphAssembler::Bind::<1>((*this).gasm_ as *mut GraphAssembler, loop_header);
            let i = GraphAssemblerLabel_1::PhiAt_203::<internal_Union_e13b5<Smi, HeapNumber>>(loop_header, 0);
            GraphAssembler::BranchWithHint(
                (*this).gasm_ as *mut GraphAssembler,
                __Cr_function_fn_a4b11::__Cr_call_T_const_bc355(&raw const (*this).cond_, i).to_Node_ptr(),
                loop_body,
                loop_exit,
                branch_hint::kTrue,
            );
            GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, loop_body);
            __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_call_T_const_031c3(body, i);
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).gasm_ as *mut GraphAssembler,
                loop_header,
                __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_call_T_const_bc355(
                    &raw const (*this).step_,
                    i,
                ),
            );
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, loop_exit);
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn ForZeroUntil(
        ret: *mut JSCallReducerAssembler_ForBuilder0,
        this: *mut Self,
        excluded_limit: TNode_Number,
    ) {
        let initial_value = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let cond = JSCallReducerAssembler_ForZeroUntil_Lambda_305 { this_: this, excluded_limit };
        let step = JSCallReducerAssembler_ForZeroUntil_Lambda_308 { this_: this };
        *ret = {
            rt::temp!(t_1, __Cr_function_fn_a4b11);
            rt::temp!(t_2, __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>);
            __Cr_function_fn_a4b11::__Cr_ctor_Lambda_void_Lambda_647_ab81f(t_1.p(), cond);
            JSCallReducerAssembler_ForBuilder0::new(this as *mut JSGraphAssembler, initial_value, t_1.live(), {
                __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_7ed03(
                    t_2.p(),
                    step,
                );
                t_2.live()
            })
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ForZeroUntil_Lambda_305 {
    pub this_: *mut JSCallReducerAssembler,
    pub excluded_limit: TNode_Number,
}

impl JSCallReducerAssembler_ForZeroUntil_Lambda_305 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode<Boolean> {
        JSGraphAssembler::NumberLessThan((*this).this_ as *mut JSGraphAssembler, i, (*this).excluded_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ForZeroUntil_Lambda_308 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ForZeroUntil_Lambda_308 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode_Number {
        JSGraphAssembler::NumberAdd(
            (*this).this_ as *mut JSGraphAssembler,
            i,
            JSGraphAssembler::OneConstant((*this).this_ as *mut JSGraphAssembler),
        )
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn Forever(
        ret: *mut JSCallReducerAssembler_ForBuilder0,
        this: *mut Self,
        initial_value: TNode_Number,
        step: *const __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
    ) {
        *ret = {
            rt::temp!(t_1, __Cr_function_fn_a4b11);
            __Cr_function_fn_a4b11::__Cr_ctor_Lambda_void_Lambda_647_97535(
                t_1.p(),
                JSCallReducerAssembler_Forever_Lambda { this_: this },
            );
            JSCallReducerAssembler_ForBuilder0::new(this as *mut JSGraphAssembler, initial_value, t_1.live(), step)
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_Forever_Lambda {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_Forever_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: TNode_Number) -> TNode<Boolean> {
        JSGraphAssembler::TrueConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ForBuilder1 {
    pub gasm_: *mut JSGraphAssembler,
    pub initial_value_: TNode_Number,
    pub cond_: __Cr_function_fn_a4b11,
    pub step_: __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
    pub body_: __Cr_function_fn_667a0,
    pub initial_arg0_: TNode<Object>,
}

impl rt::Destroy for JSCallReducerAssembler_ForBuilder1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducerAssembler_ForBuilder1) { JSCallReducerAssembler_ForBuilder1::dtor(this) }
}

impl JSCallReducerAssembler_ForBuilder1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_667a0::__Cr_dtor_5a4c8(&raw mut (*this).body_);
        __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_dtor_ef514(&raw mut (*this).step_);
        __Cr_function_fn_a4b11::__Cr_dtor_6c112(&raw mut (*this).cond_);
    }

    #[inline]
    pub unsafe fn new(
        gasm: *mut JSGraphAssembler,
        initial_value: TNode_Number,
        cond: *const __Cr_function_fn_a4b11,
        step: *const __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
        initial_arg0: TNode<Object>,
    ) -> Self {
        Self {
            gasm_: gasm,
            initial_value_: initial_value,
            cond_: __Cr_function_fn_a4b11::__Cr_new_function_fn_ref_47277(cond),
            step_: __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_new_function_fn_ref_2de90(step),
            body_: __Cr_function_fn_667a0::__Cr_new_01e84(),
            initial_arg0_: initial_arg0,
        }
    }

    #[inline]
    pub unsafe fn Do(this: *mut Self, body: *const __Cr_function_fn_667a0) -> *mut Self {
        __Cr_function_fn_667a0::__Cr_op_assign_function_fn_ref_09d6e(&raw mut (*this).body_, body);
        this
    }

    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode<Object> {
        let mut loop_exit = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeDeferredLabel_MachineRepresentation(
            &raw mut loop_exit,
            (*this).gasm_ as *mut GraphAssembler,
            Self::kPhiRepresentation,
        );
        let mut arg0: TNode<Object>;
        {
            rt::local!(loop_scope, GraphAssembler_LoopScope_9_9);
            GraphAssembler_LoopScope_9_9::ctor(loop_scope, (*this).gasm_ as *mut GraphAssembler);
            let _loop_scope = rt::guard(loop_scope);
            let loop_header = GraphAssembler_LoopScope_9_9::loop_header_label(loop_scope);
            let mut loop_body = rt::room!(GraphAssemblerLabel_1);
            GraphAssembler::MakeDeferredLabel_MachineRepresentation(
                &raw mut loop_body,
                (*this).gasm_ as *mut GraphAssembler,
                Self::kPhiRepresentation,
            );
            GraphAssembler::Goto_TNode_Number_TNode_Object(
                (*this).gasm_ as *mut GraphAssembler,
                loop_header,
                (*this).initial_value_,
                (*this).initial_arg0_,
            );
            GraphAssembler::Bind::<2>((*this).gasm_ as *mut GraphAssembler, loop_header);
            let i = GraphAssemblerLabel_2::PhiAt_203::<internal_Union_e13b5<Smi, HeapNumber>>(loop_header, 0);
            arg0 = GraphAssemblerLabel_2::PhiAt_203::<Object>(loop_header, 1);
            GraphAssembler::BranchWithHint_GraphAssemblerLabel_1_ptr::<Object>(
                (*this).gasm_ as *mut GraphAssembler,
                __Cr_function_fn_a4b11::__Cr_call_T_const_bc355(&raw const (*this).cond_, i).to_Node_ptr(),
                &raw mut loop_body,
                &raw mut loop_exit,
                branch_hint::kTrue,
                arg0,
            );
            GraphAssembler::Bind::<1>((*this).gasm_ as *mut GraphAssembler, &raw mut loop_body);
            __Cr_function_fn_667a0::__Cr_call_T_T_const_383b1(&raw const (*this).body_, i, &raw mut arg0);
            GraphAssembler::Goto_TNode_Number_TNode_Object(
                (*this).gasm_ as *mut GraphAssembler,
                loop_header,
                __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_call_T_const_bc355(
                    &raw const (*this).step_,
                    i,
                ),
                arg0,
            );
        }
        GraphAssembler::Bind::<1>((*this).gasm_ as *mut GraphAssembler, &raw mut loop_exit);
        TNode::<Object>::UncheckedCast(GraphAssemblerLabel_1::PhiAt_203::<Object>(&raw mut loop_exit, 0).to_Node_ptr())
    }

    #[inline]
    pub unsafe fn ValueIsUnused(this: *mut Self) {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<TNode<Object>>(&mut Self::Value(this))];
    }

    pub const kPhiRepresentation: MachineRepresentation = machine_representation::kTagged;
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn For1(
        ret: *mut JSCallReducerAssembler_ForBuilder1,
        this: *mut Self,
        initial_value: TNode_Number,
        cond: *const __Cr_function_fn_a4b11,
        step: *const __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
        initial_arg0: TNode<Object>,
    ) {
        *ret = JSCallReducerAssembler_ForBuilder1::new(
            this as *mut JSGraphAssembler,
            initial_value,
            cond,
            step,
            initial_arg0,
        );
    }

    #[inline]
    pub unsafe fn For1ZeroUntil(
        ret: *mut JSCallReducerAssembler_ForBuilder1,
        this: *mut Self,
        excluded_limit: TNode_Number,
        initial_arg0: TNode<Object>,
    ) {
        let initial_value = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let cond = JSCallReducerAssembler_For1ZeroUntil_Lambda_389 { this_: this, excluded_limit };
        let step = JSCallReducerAssembler_For1ZeroUntil_Lambda_392 { this_: this };
        *ret = {
            rt::temp!(t_1, __Cr_function_fn_a4b11);
            rt::temp!(t_2, __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>);
            __Cr_function_fn_a4b11::__Cr_ctor_Lambda_void_Lambda_647_801b5(t_1.p(), cond);
            JSCallReducerAssembler_ForBuilder1::new(
                this as *mut JSGraphAssembler,
                initial_value,
                t_1.live(),
                {
                    __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_d05b3(
                        t_2.p(),
                        step,
                    );
                    t_2.live()
                },
                initial_arg0,
            )
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_For1ZeroUntil_Lambda_389 {
    pub this_: *mut JSCallReducerAssembler,
    pub excluded_limit: TNode_Number,
}

impl JSCallReducerAssembler_For1ZeroUntil_Lambda_389 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode<Boolean> {
        JSGraphAssembler::NumberLessThan((*this).this_ as *mut JSGraphAssembler, i, (*this).excluded_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_For1ZeroUntil_Lambda_392 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_For1ZeroUntil_Lambda_392 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode_Number {
        JSGraphAssembler::NumberAdd(
            (*this).this_ as *mut JSGraphAssembler,
            i,
            JSGraphAssembler::OneConstant((*this).this_ as *mut JSGraphAssembler),
        )
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn ThrowIfNotCallable(this: *mut Self, mut maybe_callable: TNode<Object>, mut frame_state: FrameState) {
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder0_Boolean);
            rt::temp!(t_2, __Cr_function_fn_d0930);
            JSGraphAssembler::IfNot(
                t_1.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::ObjectIsCallable(this as *mut JSGraphAssembler, maybe_callable),
            );
            JSGraphAssembler_IfBuilder0_Boolean::ExpectTrue(JSGraphAssembler_IfBuilder0_Boolean::Then(t_1.live(), {
                __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_b9b7a(
                    t_2.p(),
                    JSCallReducerAssembler_ThrowIfNotCallable_Lambda {
                        this_: this,
                        maybe_callable: &raw mut maybe_callable,
                        frame_state: &raw mut frame_state,
                    },
                );
                t_2.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ThrowIfNotCallable_Lambda {
    pub this_: *mut JSCallReducerAssembler,
    pub maybe_callable: *mut TNode<Object>,
    pub frame_state: *mut FrameState,
}

impl JSCallReducerAssembler_ThrowIfNotCallable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::JSCallRuntime1(
            (*this).this_ as *mut JSGraphAssembler,
            Runtime::kThrowCalledNonCallable,
            *(*this).maybe_callable,
            JSCallReducerAssembler::ContextInput((*this).this_),
            __Cr_optional_15d95::<FrameState>::__Cr_new_T_389_124fd(*(*this).frame_state),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        );
        GraphAssembler::Unreachable((*this).this_ as *mut GraphAssembler); // The runtime call throws unconditionally.
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource {
        let p = CallParametersOf(Node::op(Self::node_ptr(this)));
        CallParameters::feedback(p)
    }

    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(
            Self::node_ptr(this),
        ))
    }

    #[inline]
    pub unsafe fn Argument(this: *const Self, index: i32) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(
            JSCallOrConstructNode::Argument(
                &JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this)).base,
                index,
            )
            .to_Node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn ArgumentOrNaN(this: *mut Self, index: i32) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(
            (if Self::ArgumentCount(this) > index {
                Self::Argument(this, index)
            } else {
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraphAssembler::NaNConstant(
                    this as *mut JSGraphAssembler,
                ))
            })
            .to_Node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn ArgumentOrUndefined(this: *mut Self, index: i32) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(
            (if Self::ArgumentCount(this) > index {
                Self::Argument(this, index)
            } else {
                TNode::<Object>::new_T::<Undefined>(JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler))
            })
            .to_Node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn ArgumentOrZeroIfUndefined(this: *mut Self, index: i32) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(GetArgumentOrZeroIfUndefined(
            &JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this)),
            index,
            JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
        ))
    }

    #[inline]
    pub unsafe fn ContextInput(this: *const Self) -> TNode<Context> {
        TNode::<Context>::UncheckedCast(NodeProperties::GetContextInput((*this).node_))
    }

    #[inline]
    pub unsafe fn FrameStateInput(this: *const Self) -> FrameState {
        FrameState::new(NodeProperties::GetFrameStateInput((*this).node_))
    }
}

pub type ArrayReduceDirection = i32;
pub mod array_reduce_direction {
    pub const kLeft: i32 = 0;
    pub const kRight: i32 = 1;
}

pub type ArrayFindVariant = i32;
pub mod array_find_variant {
    pub const kFind: i32 = 0;
    pub const kFindIndex: i32 = 1;
}

pub type ArrayEverySomeVariant = i32;
pub mod array_every_some_variant {
    pub const kEvery: i32 = 0;
    pub const kSome: i32 = 1;
}

pub type ArrayIndexOfIncludesVariant = i32;
pub mod array_index_of_includes_variant {
    pub const kIncludes: i32 = 0;
    pub const kIndexOf: i32 = 1;
}

/// This subclass bundles functionality specific to reducing iterating array
/// builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler {
    pub base: JSCallReducerAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_vtable {
    pub destroy: unsafe fn(*mut IteratingArrayBuiltinReducerAssembler),
    pub delete: unsafe fn(*mut IteratingArrayBuiltinReducerAssembler),
    pub simplified: unsafe fn(*mut IteratingArrayBuiltinReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for IteratingArrayBuiltinReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratingArrayBuiltinReducerAssembler) {
        IteratingArrayBuiltinReducerAssembler::dtor(this)
    }
}

pub static IteratingArrayBuiltinReducerAssembler_VTABLE: rt::Const<(
    rt::VTable<IteratingArrayBuiltinReducerAssembler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratingArrayBuiltinReducerAssembler_vtable {
        destroy: IteratingArrayBuiltinReducerAssembler::dtor,
        delete: |p0| unsafe {
            IteratingArrayBuiltinReducerAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
    },
},));

impl IteratingArrayBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerAssembler::dtor(this as *mut JSCallReducerAssembler); }

    /// Not all users consult turbo_inline_array_builtins; ReduceArrayPrototypePush
    /// inlines unconditionally.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, reducer: *mut JSCallReducer, node: *mut Node) {
        JSCallReducerAssembler::ctor(
            this as *mut JSCallReducerAssembler,
            reducer,
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        *(this as *mut *const rt::Table) =
            &raw const IteratingArrayBuiltinReducerAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Returns {index,value}. Assumes that the map has not changed, but possibly
    /// the length and backing store.
    #[inline]
    pub unsafe fn SafeLoadElement(
        this: *mut Self,
        kind: ElementsKind,
        o: TNode<JSArray>,
        mut index: TNode_Number,
    ) -> pair_TNode_Number_TNode_Object {
        // Make sure that the access is still in bounds, since the callback could
        // have changed the array's size.
        let length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, o, kind));
        index = JSCallReducerAssembler::CheckBounds(
            this as *mut JSCallReducerAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(index),
            length,
            <Flags<u8>>::base_new_c7c33(),
        );
        // Reload the elements pointer before calling the callback, since the
        // previous callback might have resized the array causing the elements
        // buffer to be re-allocated.
        let elements = JSGraphAssembler::LoadField_TNode_HeapObject::<HeapObject>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForJSObjectElements(),
            TNode::<HeapObject>::new_T::<JSArray>(o),
        );
        let value = JSGraphAssembler::LoadElement_Object(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForFixedArrayElement_ElementsKind(kind),
            elements,
            index,
        );
        __Cr_make_pair_T_T_525_9be21::<TNode_Number, TNode<Object>>(index, value)
    }

    #[inline]
    pub unsafe fn MaybeSkipHole(
        this: *mut Self,
        o: TNode<Object>,
        kind: ElementsKind,
        continue_label: *mut GraphAssemblerLabel_0,
    ) -> TNode<Object> {
        if !IsHoleyElementsKind(kind) {
            return o;
        }
        rt::local!(if_not_hole, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(if_not_hole, this as *mut GraphAssembler);
        GraphAssembler::BranchWithHint(
            this as *mut GraphAssembler,
            Self::HoleCheck(this, kind, o).to_Node_ptr(),
            continue_label,
            if_not_hole,
            branch_hint::kFalse,
        );
        // The contract is that we don't leak "the hole" into "user JavaScript",
        // so we must rename the {element} here to explicitly exclude "the hole"
        // from the type of {element}.
        GraphAssembler::Bind_0(this as *mut GraphAssembler, if_not_hole);
        JSCallReducerAssembler::TypeGuardNonInternal(this as *mut JSCallReducerAssembler, o)
    }

    #[inline]
    pub unsafe fn MaybeSkipHole_GraphAssemblerLabel_1_ptr<Vars0: Copy>(
        this: *mut Self,
        o: TNode<Object>,
        kind: ElementsKind,
        continue_label: *mut GraphAssemblerLabel_1,
        vars: TNode<Vars0>,
    ) -> TNode<Object> {
        if !IsHoleyElementsKind(kind) {
            return o;
        }
        let mut if_not_hole = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut if_not_hole,
            this as *mut GraphAssembler,
            internal_value_ba666,
        );
        GraphAssembler::BranchWithHint_GraphAssemblerLabel_1_ptr::<Vars0>(
            this as *mut GraphAssembler,
            Self::HoleCheck(this, kind, o).to_Node_ptr(),
            continue_label,
            &raw mut if_not_hole,
            branch_hint::kFalse,
            vars,
        );
        // The contract is that we don't leak "the hole" into "user JavaScript",
        // so we must rename the {element} here to explicitly exclude "the hole"
        // from the type of {element}.
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut if_not_hole);
        JSCallReducerAssembler::TypeGuardNonInternal(this as *mut JSCallReducerAssembler, o)
    }

    #[inline]
    pub unsafe fn LoadJSArrayLength(this: *mut Self, array: TNode<JSArray>, kind: ElementsKind) -> TNode<Smi> {
        JSGraphAssembler::LoadField_TNode_HeapObject::<Smi>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
            TNode::<HeapObject>::new_T::<JSArray>(array),
        )
    }

    #[inline]
    pub unsafe fn StoreJSArrayLength(this: *mut Self, array: TNode<JSArray>, value: TNode_Number, kind: ElementsKind) {
        JSGraphAssembler::StoreField(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
            array.to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn StoreFixedArrayBaseElement(
        this: *mut Self,
        o: TNode<FixedArrayBase>,
        index: TNode_Number,
        v: TNode<Object>,
        kind: ElementsKind,
    ) {
        JSGraphAssembler::StoreElement(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForFixedArrayElement_ElementsKind(kind),
            o.to_Node_ptr(),
            index.to_Node_ptr(),
            v.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn LoadElements(this: *mut Self, o: TNode<JSObject>) -> TNode<FixedArrayBase> {
        JSGraphAssembler::LoadField_TNode_HeapObject::<FixedArrayBase>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForJSObjectElements(),
            TNode::<HeapObject>::new_T::<JSObject>(o),
        )
    }

    #[inline]
    pub unsafe fn LoadFixedArrayBaseLength(this: *mut Self, o: TNode<FixedArrayBase>) -> TNode<Smi> {
        JSGraphAssembler::LoadField_TNode_HeapObject::<Smi>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForFixedArrayLengthLegacy(),
            TNode::<HeapObject>::new_T::<FixedArrayBase>(o),
        )
    }

    #[inline]
    pub unsafe fn HoleCheck(this: *mut Self, kind: ElementsKind, v: TNode<Object>) -> TNode<Boolean> {
        if IsDoubleElementsKind(kind) {
            JSGraphAssembler::NumberIsFloat64Hole(
                this as *mut JSGraphAssembler,
                TNode_Number::UncheckedCast(v.to_Node_ptr()),
            )
        } else {
            JSGraphAssembler::IsTheHole(this as *mut JSGraphAssembler, v)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler {
    pub base: JSCallReducerAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler_vtable {
    pub destroy: unsafe fn(*mut PromiseBuiltinReducerAssembler),
    pub delete: unsafe fn(*mut PromiseBuiltinReducerAssembler),
    pub simplified: unsafe fn(*mut PromiseBuiltinReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for PromiseBuiltinReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PromiseBuiltinReducerAssembler) { PromiseBuiltinReducerAssembler::dtor(this) }
}

pub static PromiseBuiltinReducerAssembler_VTABLE: rt::Const<(rt::VTable<PromiseBuiltinReducerAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PromiseBuiltinReducerAssembler_vtable {
            destroy: PromiseBuiltinReducerAssembler::dtor,
            delete: |p0| unsafe {
                PromiseBuiltinReducerAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
        },
    },));

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerAssembler::dtor(this as *mut JSCallReducerAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, reducer: *mut JSCallReducer, node: *mut Node) {
        JSCallReducerAssembler::ctor(
            this as *mut JSCallReducerAssembler,
            reducer,
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        *(this as *mut *const rt::Table) =
            &raw const PromiseBuiltinReducerAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ConstructArity(this: *const Self) -> i32 {
        JSConstructNodeBase::<1004>::compiler_ArgumentCount_const_394ce(
            &JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(JSCallReducerAssembler::node_ptr(
                this as *const JSCallReducerAssembler,
            )),
        )
    }

    #[inline]
    pub unsafe fn TargetInput(this: *const Self) -> TNode<Object> {
        JSConstructNodeBase::<1004>::target(&JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(
            JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
        ))
    }

    #[inline]
    pub unsafe fn NewTargetInput(this: *const Self) -> TNode<Object> {
        JSConstructNodeBase::<1004>::new_target(&JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(
            JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
        ))
    }

    #[inline]
    pub unsafe fn CreatePromise(this: *mut Self, context: TNode<Context>) -> TNode<JSPromise> {
        GraphAssembler::AddNode_534::<JSPromise>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_70::<Context>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::CreatePromise(JSGraphAssembler::javascript(this as *const JSGraphAssembler)),
                context,
                GraphAssembler::effect(this as *const GraphAssembler),
            ),
        )
    }

    #[inline]
    pub unsafe fn CreateFunctionContext(
        this: *mut Self,
        native_context: NativeContextRef,
        outer_context: TNode<Context>,
        slot_count: i32,
    ) -> TNode<Context> {
        GraphAssembler::AddNode_534::<Context>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Context>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::CreateFunctionContext(
                    JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                    ContextRef::scope_info(
                        &raw const native_context.base,
                        JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    ),
                    slot_count.wrapping_sub(Context::MIN_CONTEXT_SLOTS as i32),
                    FUNCTION_SCOPE,
                ),
                outer_context,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    #[inline]
    pub unsafe fn StoreContextNoCellSlot(
        this: *mut Self,
        context: TNode<Context>,
        slot_index: usize,
        value: TNode<Object>,
    ) {
        JSGraphAssembler::StoreField(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForContextSlot(slot_index),
            context.to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn CreateClosureFromBuiltinSharedFunctionInfo(
        this: *mut Self,
        shared: SharedFunctionInfoRef,
        context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let feedback_cell = FactoryBase::<Factory>::internal_many_closures_cell_60126(Isolate::factory(
            JSGraphAssembler::isolate(this as *const JSGraphAssembler),
        )
            as *mut FactoryBase<Factory>);
        GraphAssembler::AddNode_534::<JSFunction>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_T_Effect_Control_70::<HeapObject, Context>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::CreateClosure(JSGraphAssembler::javascript(this as *const JSGraphAssembler), shared),
                JSGraphAssembler::HeapConstant(
                    this as *mut JSGraphAssembler,
                    Handle::<HeapObject>::new_T_172::<FeedbackCell>(feedback_cell),
                ),
                context,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    #[inline]
    pub unsafe fn CallPromiseExecutor(
        this: *mut Self,
        mut executor: TNode<Object>,
        mut resolve: TNode<JSFunction>,
        mut reject: TNode<JSFunction>,
        mut frame_state: FrameState,
    ) {
        let mut n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let p = JSConstructNodeBase::<1004>::Parameters(&raw const n);
        let mut no_feedback_source = FeedbackSource::new();
        let mut no_feedback = JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler).to_Node_ptr();
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_572ce(
                t_1.p(),
                PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda {
                    this_: this,
                    p,
                    no_feedback_source: &raw mut no_feedback_source,
                    executor: &raw mut executor,
                    resolve: &raw mut resolve,
                    reject: &raw mut reject,
                    no_feedback: &raw mut no_feedback,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub p: *const ConstructParameters,
    pub no_feedback_source: *mut FeedbackSource,
    pub executor: *mut TNode<Object>,
    pub resolve: *mut TNode<JSFunction>,
    pub reject: *mut TNode<JSFunction>,
    pub no_feedback: *mut *mut Node,
    pub n: *mut JSConstructNodeBase<1004>,
    pub frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_ef7d(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::Call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::ArityForArgc(2) as usize,
                    ConstructParameters::frequency((*this).p),
                    (*this).no_feedback_source,
                    convert_receiver_mode::kNullOrUndefined,
                    speculation_mode::kDisallowSpeculation,
                    call_feedback_relation::kUnrelated,
                ),
                *(*this).executor,
                JSGraphAssembler::UndefinedConstant((*this).this_ as *mut JSGraphAssembler),
                *(*this).resolve,
                *(*this).reject,
                *(*this).no_feedback,
                (*(*this).n).base.base.context(),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn CallPromiseReject(
        this: *mut Self,
        mut reject: TNode<JSFunction>,
        mut exception: TNode<Object>,
        mut frame_state: FrameState,
    ) {
        let mut n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let p = JSConstructNodeBase::<1004>::Parameters(&raw const n);
        let mut no_feedback_source = FeedbackSource::new();
        let mut no_feedback = JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler).to_Node_ptr();
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_c7128(
                t_1.p(),
                PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda {
                    this_: this,
                    p,
                    no_feedback_source: &raw mut no_feedback_source,
                    reject: &raw mut reject,
                    exception: &raw mut exception,
                    no_feedback: &raw mut no_feedback,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub p: *const ConstructParameters,
    pub no_feedback_source: *mut FeedbackSource,
    pub reject: *mut TNode<JSFunction>,
    pub exception: *mut TNode<Object>,
    pub no_feedback: *mut *mut Node,
    pub n: *mut JSConstructNodeBase<1004>,
    pub frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_JSFunction_6783(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::Call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::ArityForArgc(1) as usize,
                    ConstructParameters::frequency((*this).p),
                    (*this).no_feedback_source,
                    convert_receiver_mode::kNullOrUndefined,
                    speculation_mode::kDisallowSpeculation,
                    call_feedback_relation::kUnrelated,
                ),
                *(*this).reject,
                JSGraphAssembler::UndefinedConstant((*this).this_ as *mut JSGraphAssembler),
                *(*this).exception,
                *(*this).no_feedback,
                (*(*this).n).base.base.context(),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallReducerAssembler {
    pub base: JSCallReducerAssembler,
    pub c_function_: FastApiCallFunction,
    pub function_template_info_: FunctionTemplateInfoRef,
    pub receiver_: *mut Node,
    pub shared_: SharedFunctionInfoRef,
    pub target_: *mut Node,
    pub arity_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallReducerAssembler_vtable {
    pub destroy: unsafe fn(*mut FastApiCallReducerAssembler),
    pub delete: unsafe fn(*mut FastApiCallReducerAssembler),
    pub simplified: unsafe fn(*mut FastApiCallReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for FastApiCallReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastApiCallReducerAssembler) { FastApiCallReducerAssembler::dtor(this) }
}

pub static FastApiCallReducerAssembler_VTABLE: rt::Const<(rt::VTable<FastApiCallReducerAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FastApiCallReducerAssembler_vtable {
            destroy: FastApiCallReducerAssembler::dtor,
            delete: |p0| unsafe {
                FastApiCallReducerAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
        },
    },));

impl FastApiCallReducerAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSCallReducerAssembler::dtor(this as *mut JSCallReducerAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        reducer: *mut JSCallReducer,
        node: *mut Node,
        function_template_info: FunctionTemplateInfoRef,
        c_function: FastApiCallFunction,
        receiver: *mut Node,
        shared: SharedFunctionInfoRef,
        target: *mut Node,
        arity: i32,
        effect: *mut Node,
    ) {
        JSCallReducerAssembler::ctor(
            this as *mut JSCallReducerAssembler,
            reducer,
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        *(this as *mut *const rt::Table) = &raw const FastApiCallReducerAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).c_function_ = c_function;
        (*this).function_template_info_ = function_template_info;
        (*this).receiver_ = receiver;
        (*this).shared_ = shared;
        (*this).target_ = target;
        (*this).arity_ = arity;
        GraphAssembler::InitializeEffectControl(
            this as *mut GraphAssembler,
            effect,
            NodeProperties::GetControlInput(node, 0),
        );
    }

    #[inline]
    pub unsafe fn ReduceFastApiCall(this: *mut Self) -> TNode<Object> {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        // C arguments include the receiver at index 0. Thus C index 1 corresponds
        // to the JS argument 0, etc.
        // All functions in c_candidate_functions_ have the same number of
        // arguments, so extract c_argument_count from the first function.
        let c_argument_count = (*(*this).c_function_.signature).ArgumentCount() as i32;
        let _cmp = CmpGEImpl_i32_i32(c_argument_count, Self::kReceiver);
        rt::check!(_cmp, V8_Fatal, c"c_argument_count >= kReceiver");
        // Arguments for CallApiCallbackOptimizedXXX builtin including
        // context, see CallApiCallbackOptimizedDescriptor.
        // JS arguments.
        let slow_arg_count = (Self::kSlowBuiltinParams + Self::kReceiver).wrapping_add((*this).arity_);
        let value_input_count = FastApiCallNode::ArityForArgc(c_argument_count, slow_arg_count);
        rt::local!(inputs, base_SmallVector_fb147<*mut Node, 16>);
        <base_SmallVector_fb147<*mut Node, 16>>::ctor_usize_T::<{ base_kInlineSize_d7631 }>(
            inputs,
            value_input_count.wrapping_add(Self::kEffectAndControl) as usize,
            rt::zeroed!(allocator<*mut Node>),
        );
        let _inputs = rt::guard(inputs);
        let mut cursor: i32 = 0;
        let v_1 = cursor;
        cursor = v_1.wrapping_add(1);
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_1 as usize) = (*this).receiver_;
        // TODO(turbofan): Consider refactoring CFunctionInfo to distinguish
        // between receiver and arguments, simplifying this (and related) spots.
        let js_args_count = c_argument_count.wrapping_sub(Self::kReceiver);
        for i in 0..js_args_count {
            if i < JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) {
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_2 as usize) =
                    JSCallOrConstructNode::Argument(&raw const n.base, i).to_Node_ptr();
            } else {
                *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
                    let v_3 = cursor;
                    cursor = v_3.wrapping_add(1);
                    v_3
                } as usize) = JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler).to_Node_ptr();
            }
        }
        // Here we add the arguments for the slow call, which will be
        // reconstructed at a later phase. Those are effectively the same
        // arguments as for the fast call, but we want to have them as
        // separate inputs, so that SimplifiedLowering can provide the best
        // possible UseInfos for each of them. The inputs to FastApiCall
        // look like:
        // [receiver, ... C arguments, callback data,
        //  slow call code, external constant for function, argc,
        //  FunctionTemplateInfo, holder, receiver, ... JS arguments,
        //  context, new frame state].
        let no_profiling = CompilationDependencies::DependOnNoProfilingProtector(JSHeapBroker::dependencies(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        ));
        let call_api_callback = Builtins::CallableFor(
            JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
        );
        let cid = call_api_callback.descriptor();
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
            &raw const cid,
            (*this).arity_.wrapping_add(Self::kReceiver),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        rt::local!(overloads, ZoneVector<CFunctionInfoWithDetails>);
        FunctionTemplateInfoRef::c_functions_with_signatures(
            overloads,
            &raw const (*this).function_template_info_,
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        );
        let overloads_count = ZoneVector::<CFunctionInfoWithDetails>::size(overloads);
        let mut c_functions = ZoneVector::<usize>::internal_new_usize_Zone_ptr_72cc5(
            overloads_count,
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
        );
        let mut c_signatures = ZoneVector::<*const CFunctionInfo>::internal_new_usize_Zone_ptr_e5e2b(
            overloads_count,
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
        );
        for i in 0..overloads_count {
            *ZoneVector::<usize>::op_index(&raw mut c_functions, i) =
                (*ZoneVector::<CFunctionInfoWithDetails>::op_index_const(overloads, i)).address;
            *ZoneVector::<*const CFunctionInfo>::op_index(&raw mut c_signatures, i) =
                (*ZoneVector::<CFunctionInfoWithDetails>::op_index_const(overloads, i)).signature;
        }
        let mut api_function = ApiFunction::new(FunctionTemplateInfoRef::callback(
            &raw const (*this).function_template_info_,
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        ));
        let function_reference = ExternalReference::Create_Isolate_ptr(
            JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            &raw mut api_function,
            ExternalReference::DIRECT_API_CALL,
            ZoneVector::<usize>::data(&raw mut c_functions),
            ZoneVector::<*const CFunctionInfo>::data(&raw mut c_signatures),
            overloads_count as u32,
        );
        // LINT.IfChange
        // TODO(crbug.com/418936518): Support deopt for functions with return value.
        let error_message = JSGraph::SmiConstant(
            JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            abort_reason::kUnsupportedDeopt as i32,
        );
        let continuation_frame_state: *mut Node = if (*CFunctionInfo::ReturnInfo((*this).c_function_.signature))
            .GetType()
            == c_type_info_type::kVoid
        {
            CreateInlinedApiFunctionFrameState(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                (*this).shared_,
                (*this).target_,
                JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler).to_Node_ptr(),
                (*this).receiver_,
                JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler).base.base.to_Node_ptr(),
            )
        } else {
            CreateStubBuiltinContinuationFrameState(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                builtin::Abort,
                JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler).to_Node_ptr(),
                &raw const error_message,
                1,
                JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler).base.base.to_Node_ptr(),
                continuation_frame_state_mode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_Node_ptr()
        };
        // The `DeoptimizationEntry_LazyAfterFastCall` builtin currently sets the
        // return value unconditionally to `undefined`. If a continuation builtin is
        // set up here, then the entry builtin should not overwrite the return
        // value.
        // LINT.ThenChange(/src/builtins/x64/builtins-x64.cc:DeoptAfterFastCallSetReturnValue)

        // Callback data value for fast Api calls. Unlike slow Api calls, the fast
        // variant passes callback data directly.
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
            let v_4 = cursor;
            cursor = v_4.wrapping_add(1);
            v_4
        } as usize) = JSGraphAssembler::Constant(
            this as *mut JSGraphAssembler,
            FunctionTemplateInfoRef::callback_data(
                &raw const (*this).function_template_info_,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            )
            .compiler_value_const_89a8a(),
        )
        .to_Node_ptr();
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
            let v_5 = cursor;
            cursor = v_5.wrapping_add(1);
            v_5
        } as usize) = JSGraphAssembler::HeapConstant(
            this as *mut JSGraphAssembler,
            Handle::<HeapObject>::new_T_172::<Code>(call_api_callback.code()),
        )
        .to_Node_ptr();
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
            let v_6 = cursor;
            cursor = v_6.wrapping_add(1);
            v_6
        } as usize) = GraphAssembler::ExternalConstant(this as *mut GraphAssembler, function_reference);
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
            let v_7 = cursor;
            cursor = v_7.wrapping_add(1);
            v_7
        } as usize) =
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, (*this).arity_ as f64).to_Node_ptr();
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
            let v_8 = cursor;
            cursor = v_8.wrapping_add(1);
            v_8
        } as usize) = JSGraphAssembler::HeapConstant(
            this as *mut JSGraphAssembler,
            Handle::<HeapObject>::new_T_172::<FunctionTemplateInfo>(FunctionTemplateInfoRef::object(
                &raw const (*this).function_template_info_,
            )),
        )
        .to_Node_ptr();
        let v_9 = cursor;
        cursor = v_9.wrapping_add(1);
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_9 as usize) = (*this).receiver_;
        for i in 0..(*this).arity_ {
            let v_10 = cursor;
            cursor = v_10.wrapping_add(1);
            *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_10 as usize) =
                JSCallReducerAssembler::Argument(this as *const JSCallReducerAssembler, i).to_Node_ptr();
        }
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, {
            let v_11 = cursor;
            cursor = v_11.wrapping_add(1);
            v_11
        } as usize) = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler).to_Node_ptr();
        let v_12 = cursor;
        cursor = v_12.wrapping_add(1);
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_12 as usize) = continuation_frame_state;
        let v_13 = cursor;
        cursor = v_13.wrapping_add(1);
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_13 as usize) =
            GraphAssembler::effect(this as *const GraphAssembler).base.to_Node_ptr();
        let v_14 = cursor;
        cursor = v_14.wrapping_add(1);
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(inputs, v_14 as usize) =
            GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr();
        Self::FastApiCall(
            this,
            call_descriptor,
            <base_SmallVector_fb147<*mut Node, 16>>::begin(inputs),
            <base_SmallVector_fb147<*mut Node, 16>>::size(inputs),
        )
    }

    pub const kEffectAndControl: i32 = 2;

    /// Api function address, argc, FunctionTemplateInfo, context.
    /// See CallApiCallbackOptimizedDescriptor.
    pub const kSlowBuiltinParams: i32 = 4;

    pub const kReceiver: i32 = 1;

    #[inline]
    pub unsafe fn FastApiCall(
        this: *mut Self,
        descriptor: *mut CallDescriptor,
        inputs: *mut *mut Node,
        inputs_size: usize,
    ) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_i32(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::FastApiCall(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    (*this).c_function_,
                    JSCallReducerAssembler::feedback(this as *const JSCallReducerAssembler),
                    descriptor,
                ),
                inputs_size as i32,
                inputs,
                false,
            ),
        )
    }
}

impl JSCallReducerAssembler {
    /// Simplified operators.
    pub unsafe fn SpeculativeToNumber(
        this: *mut Self,
        value: TNode<Object>,
        hint: NumberOperationHint,
    ) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    hint,
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckSmi(this: *mut Self, value: TNode<Object>) -> TNode<Smi> {
        GraphAssembler::AddNode_534::<Smi>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckSmi(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckNumber(this: *mut Self, value: TNode<Object>) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckNumber(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckString(this: *mut Self, value: TNode<Object>) -> TNode<String_> {
        GraphAssembler::AddNode_534::<String_>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckString(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckBounds(
        this: *mut Self,
        value: TNode<Object>,
        limit: TNode_Number,
        flags: Flags<u8>,
    ) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_T_Effect_Control_70::<Object, internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckBounds(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                    flags,
                ),
                value,
                limit,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    /// Common operators.
    pub unsafe fn TypeGuardUnsignedSmall(this: *mut Self, value: TNode<Object>) -> TNode<Smi> {
        TNode::<Smi>::UncheckedCast(
            GraphAssembler::TypeGuard_T::<Object>(this as *mut GraphAssembler, Type::UnsignedSmall(), value)
                .to_Node_ptr(),
        )
    }

    pub unsafe fn TypeGuardNonInternal(this: *mut Self, value: TNode<Object>) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(
            GraphAssembler::TypeGuard_T::<Object>(this as *mut GraphAssembler, Type::NonInternal(), value)
                .to_Node_ptr(),
        )
    }

    pub unsafe fn TypeGuardFixedArrayLength(this: *mut Self, value: TNode<Object>) -> TNode_Number {
        TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_T::<Object>(
                this as *mut GraphAssembler,
                (*TypeCache::Get()).kFixedArrayLengthType,
                value,
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn Call4(
        this: *mut Self,
        callable: *const Callable,
        context: TNode<Context>,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        arg2: TNode<Object>,
        arg3: TNode<Object>,
    ) -> TNode<Object> {
        // TODO(jgruber): Make this more generic. Currently it's fitted to its single
        // callsite.
        let desc = Linkage::GetStubCallDescriptor(
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
            &(*callable).descriptor(),
            (*callable).descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            <Flags<u8>>::base_new_T_a7beb(Operator::kEliminatable),
            stub_call_mode::kCallCodeObject,
        );
        TNode::<Object>::UncheckedCast(
            GraphAssembler::Call_TNode_Object_c5a5(
                this as *mut GraphAssembler,
                desc,
                JSGraphAssembler::HeapConstant(
                    this as *mut JSGraphAssembler,
                    Handle::<HeapObject>::new_T_172::<Code>((*callable).code()),
                )
                .to_Node_ptr(),
                arg0,
                arg1,
                arg2,
                arg3,
                context,
            )
            .to_Node_ptr(),
        )
    }

    /// Javascript operators.
    pub unsafe fn JSCall2(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this));
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_56549(
                t_1.p(),
                JSCallReducerAssembler_JSCall2_Lambda {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_JSCall2_Lambda {
    pub this_: *mut JSCallReducerAssembler,
    pub p: *const CallParameters,
    pub function: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub n: *mut JSCallNodeBase<997>,
    pub frame_state: *mut FrameState,
}

impl JSCallReducerAssembler_JSCall2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_36f9(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::Call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::ArityForArgc(2) as usize,
                    CallParameters::frequency((*this).p),
                    CallParameters::feedback((*this).p),
                    convert_receiver_mode::kAny,
                    CallParameters::speculation_mode((*this).p),
                    call_feedback_relation::kUnrelated,
                ),
                *(*this).function,
                *(*this).this_arg,
                *(*this).arg0,
                *(*this).arg1,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::ContextInput((*this).this_),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn JSCall3(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut arg2: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this));
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_2a3a4(
                t_1.p(),
                JSCallReducerAssembler_JSCall3_Lambda {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    arg2: &raw mut arg2,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_JSCall3_Lambda {
    pub this_: *mut JSCallReducerAssembler,
    pub p: *const CallParameters,
    pub function: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub arg2: *mut TNode<Object>,
    pub n: *mut JSCallNodeBase<997>,
    pub frame_state: *mut FrameState,
}

impl JSCallReducerAssembler_JSCall3_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_1318(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::Call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::ArityForArgc(3) as usize,
                    CallParameters::frequency((*this).p),
                    CallParameters::feedback((*this).p),
                    convert_receiver_mode::kAny,
                    CallParameters::speculation_mode((*this).p),
                    call_feedback_relation::kUnrelated,
                ),
                *(*this).function,
                *(*this).this_arg,
                *(*this).arg0,
                *(*this).arg1,
                *(*this).arg2,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::ContextInput((*this).this_),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn JSCall4(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut arg2: TNode<Object>,
        mut arg3: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(Self::node_ptr(this));
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_2dfa5(
                t_1.p(),
                JSCallReducerAssembler_JSCall4_Lambda {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    arg2: &raw mut arg2,
                    arg3: &raw mut arg3,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_JSCall4_Lambda {
    pub this_: *mut JSCallReducerAssembler,
    pub p: *const CallParameters,
    pub function: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub arg2: *mut TNode<Object>,
    pub arg3: *mut TNode<Object>,
    pub n: *mut JSCallNodeBase<997>,
    pub frame_state: *mut FrameState,
}

impl JSCallReducerAssembler_JSCall4_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_669f(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::Call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::ArityForArgc(4) as usize,
                    CallParameters::frequency((*this).p),
                    CallParameters::feedback((*this).p),
                    convert_receiver_mode::kAny,
                    CallParameters::speculation_mode((*this).p),
                    call_feedback_relation::kUnrelated,
                ),
                *(*this).function,
                *(*this).this_arg,
                *(*this).arg0,
                *(*this).arg1,
                *(*this).arg2,
                *(*this).arg3,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::ContextInput((*this).this_),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl JSCallReducerAssembler {
    /// Emplace a copy of the call node into the graph at current effect/control.
    pub unsafe fn CopyNode(this: *mut Self) -> TNode<Object> {
        rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_1db17(
            t_1.p(),
            JSCallReducerAssembler_CopyNode_Lambda { this_: this },
        );
        JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_1.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_CopyNode_Lambda {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_CopyNode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let copy = TFGraph::CloneNode(
            GraphAssembler::graph((*this).this_ as *const GraphAssembler),
            JSCallReducerAssembler::node_ptr((*this).this_),
        );
        NodeProperties::ReplaceEffectInput(
            copy,
            GraphAssembler::effect((*this).this_ as *const GraphAssembler).base.to_Node_ptr(),
            0,
        );
        NodeProperties::ReplaceControlInput(
            copy,
            GraphAssembler::control((*this).this_ as *const GraphAssembler).base.to_Node_ptr(),
            0,
        );
        GraphAssembler::AddNode_534::<Object>((*this).this_ as *mut GraphAssembler, copy)
    }
}

impl JSCallReducerAssembler {
    /// Used in special cases in which we are certain CreateArray does not throw.
    pub unsafe fn CreateArrayNoThrow(
        this: *mut Self,
        ctor: TNode<Object>,
        size: TNode_Number,
        frame_state: FrameState,
    ) -> TNode<JSArray> {
        GraphAssembler::AddNode_534::<JSArray>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_17b1(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::CreateArray(
                    JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                    1,
                    OptionalRef::<AllocationSiteRef>::new_nullopt_t(nullopt),
                    Self::feedback(this),
                ),
                ctor,
                ctor,
                size,
                Self::ContextInput(this),
                frame_state,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn AllocateEmptyJSArray(
        this: *mut Self,
        kind: ElementsKind,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        // TODO(jgruber): Port AllocationBuilder to JSGraphAssembler.
        let map = NativeContextRef::GetInitialJSArrayMap(
            &raw const native_context,
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            kind,
        );
        let mut ab = AllocationBuilder::new(
            JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            GraphAssembler::effect(this as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr(),
        );
        AllocationBuilder::Allocate(
            &raw mut ab,
            MapRef::instance_size(&raw const map),
            allocation_type::kYoung,
            Type::Array(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut ab,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map.base.base,
        );
        let empty_fixed_array =
            JSGraph::EmptyFixedArrayConstant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_Node_ptr();
        AllocationBuilder::Store(
            &raw mut ab,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            empty_fixed_array,
        );
        AllocationBuilder::Store(&raw mut ab, &AccessBuilder::ForJSObjectElements(), empty_fixed_array);
        AllocationBuilder::Store(
            &raw mut ab,
            &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
            JSGraph::ZeroConstant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_Node_ptr(),
        );
        let mut i: i32 = 0;
        while i < MapRef::GetInObjectProperties(&raw const map) {
            AllocationBuilder::Store(
                &raw mut ab,
                &AccessBuilder::ForJSObjectInObjectProperty(map, i, MachineType::AnyTagged()),
                JSGraph::UndefinedConstant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_Node_ptr(),
            );
            i += 1;
        }
        let result = AllocationBuilder::Finish(&raw mut ab);
        GraphAssembler::InitializeEffectControl(
            this as *mut GraphAssembler,
            result,
            GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr(),
        );
        TNode::<JSArray>::UncheckedCast(result)
    }

    pub unsafe fn LoadMapElementsKind(this: *mut Self, map: TNode<Map>) -> TNode_Number {
        let bit_field2 = JSGraphAssembler::LoadField_TNode_HeapObject::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForMapBitField2(),
            TNode::<HeapObject>::new_T::<Map>(map),
        );
        JSGraphAssembler::NumberShiftRightLogical(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberBitwiseAnd(
                this as *mut JSGraphAssembler,
                bit_field2,
                JSGraphAssembler::NumberConstant(
                    this as *mut JSGraphAssembler,
                    BitField_ElementsKind_2_6_u8::base_kMask_02778 as f64,
                ),
            ),
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, base_kShift_e82a8 as f64),
        )
    }

    pub unsafe fn ReduceMathUnary(this: *mut Self, op: *const Operator) -> TNode<Object> {
        let input = Self::Argument(this, 0);
        let input_as_number = Self::SpeculativeToNumber(this, input, number_operation_hint::kNumberOrOddball);
        TNode::<Object>::UncheckedCast(TFGraph::NewNode_Operator_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            GraphAssembler::graph(this as *const GraphAssembler),
            op,
            input_as_number,
        ))
    }

    pub unsafe fn ReduceMathBinary(this: *mut Self, op: *const Operator) -> TNode<Object> {
        let left = Self::Argument(this, 0);
        let right = Self::ArgumentOrNaN(this, 1);
        let left_number = Self::SpeculativeToNumber(this, left, number_operation_hint::kNumberOrOddball);
        let right_number = Self::SpeculativeToNumber(this, right, number_operation_hint::kNumberOrOddball);
        TNode::<Object>::UncheckedCast(TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            GraphAssembler::graph(this as *const GraphAssembler),
            op,
            left_number,
            right_number,
        ))
    }

    pub unsafe fn ReduceStringPrototypeSubstring(this: *mut Self) -> TNode<String_> {
        let receiver = Self::ReceiverInput(this);
        let start = Self::Argument(this, 0);
        let mut end = Self::ArgumentOrUndefined(this, 1);
        let receiver_string = Self::CheckString(this, receiver);
        let start_smi = TNode_Number::new_T::<Smi>(Self::CheckSmi(this, start));
        let mut length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        let end_smi: TNode_Number = {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
            JSGraphAssembler::SelectIf_Number(
                t_1.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::IsUndefined(this as *mut JSGraphAssembler, end),
            );
            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectFalse(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_1.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_bd91f(
                                t_2.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008 {
                                    length: &raw mut length,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_d812e(
                                t_3.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009 {
                                    this_: this,
                                    end: &raw mut end,
                                },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        };
        let zero =
            TNode_Number::UncheckedCast(JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler).to_Node_ptr());
        let finalStart = JSGraphAssembler::NumberMin(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberMax(this as *mut JSGraphAssembler, start_smi, zero),
            length,
        );
        let finalEnd = JSGraphAssembler::NumberMin(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberMax(this as *mut JSGraphAssembler, end_smi, zero),
            length,
        );
        let from = JSGraphAssembler::NumberMin(this as *mut JSGraphAssembler, finalStart, finalEnd);
        let to = JSGraphAssembler::NumberMax(this as *mut JSGraphAssembler, finalStart, finalEnd);
        JSGraphAssembler::StringSubstring(this as *mut JSGraphAssembler, receiver_string, from, to)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008 {
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009 {
    pub this_: *mut JSCallReducerAssembler,
    pub end: *mut TNode<Object>,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        JSCallReducerAssembler::CheckSmi((*this).this_, *(*this).end)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceStringPrototypeStartsWith_StringRef(
        this: *mut Self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        let receiver = Self::ReceiverInput(this);
        let start = Self::ArgumentOrZeroIfUndefined(this, 1);
        let receiver_string = Self::CheckString(this, receiver);
        let start_smi = Self::CheckSmi(this, start);
        let length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        let zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let clamped_start = JSGraphAssembler::NumberMin(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberMax(this as *mut JSGraphAssembler, TNode_Number::new_T::<Smi>(start_smi), zero),
            length,
        );
        let search_string_length = StringRef::length(&raw const search_element_string) as i32;
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        let search_string_too_long = JSGraphAssembler::NumberLessThan(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberSubtract(this as *mut JSGraphAssembler, length, clamped_start),
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, search_string_length as f64),
        );
        GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T::<Boolean>(
            this as *mut GraphAssembler,
            search_string_too_long.to_Node_ptr(),
            &raw mut out,
            branch_hint::kFalse,
            JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler),
        );
        const { assert!(String_::kMaxLength <= kSmiMaxValue as u32) };
        for i in 0..search_string_length {
            let k = JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, i as f64);
            let receiver_string_position = TNode_Number::UncheckedCast(
                GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    Type::UnsignedSmall(),
                    JSGraphAssembler::NumberAdd(this as *mut JSGraphAssembler, k, clamped_start),
                )
                .to_Node_ptr(),
            );
            let receiver_string_char = JSGraphAssembler::StringCharCodeAt(
                this as *mut JSGraphAssembler,
                receiver_string,
                receiver_string_position,
            );
            let search_string_char = JSGraph::ConstantNoHole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                *__Cr_optional_15d95::<u16>::__Cr_value_35947(&mut StringRef::GetChar(
                    &raw const search_element_string,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    i as u32,
                )) as f64,
            );
            let is_equal = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberEqual(JSGraphAssembler::simplified(this as *mut JSGraphAssembler)),
                search_string_char,
                receiver_string_char,
            );
            GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<Boolean>(
                this as *mut GraphAssembler,
                is_equal,
                &raw mut out,
                JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::TrueConstant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Boolean>(&raw mut out, 0)
    }

    pub unsafe fn ReduceStringPrototypeStartsWith(this: *mut Self) -> TNode<Boolean> {
        let receiver = Self::ReceiverInput(this);
        let search_element = Self::ArgumentOrUndefined(this, 0);
        let start = Self::ArgumentOrZeroIfUndefined(this, 1);
        let mut receiver_string = Self::CheckString(this, receiver);
        let mut search_string = Self::CheckString(this, search_element);
        let start_smi = Self::CheckSmi(this, start);
        let length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        let zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let mut clamped_start = JSGraphAssembler::NumberMin(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberMax(this as *mut JSGraphAssembler, TNode_Number::new_T::<Smi>(start_smi), zero),
            length,
        );
        let search_string_length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, search_string);
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        let search_string_too_long = JSGraphAssembler::NumberLessThan(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::NumberSubtract(this as *mut JSGraphAssembler, length, clamped_start),
            search_string_length,
        );
        GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T::<Boolean>(
            this as *mut GraphAssembler,
            search_string_too_long.to_Node_ptr(),
            &raw mut out,
            branch_hint::kFalse,
            JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler),
        );
        const { assert!(String_::kMaxLength <= kSmiMaxValue as u32) };
        {
            rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
            Self::ForZeroUntil(t_1.p(), this, search_string_length);
            JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_90c15(t_2.p(), JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda { this_: this, clamped_start: &raw mut clamped_start, receiver_string: &raw mut receiver_string, search_string: &raw mut search_string, out: &raw mut out });
                t_2.live()
            });
        }
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::TrueConstant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda {
    pub this_: *mut JSCallReducerAssembler,
    pub clamped_start: *mut TNode_Number,
    pub receiver_string: *mut TNode<String_>,
    pub search_string: *mut TNode<String_>,
    pub out: *mut GraphAssemblerLabel_1,
}

impl JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        let receiver_string_position = TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::UnsignedSmall(),
                JSGraphAssembler::NumberAdd((*this).this_ as *mut JSGraphAssembler, k, *(*this).clamped_start),
            )
            .to_Node_ptr(),
        );
        let receiver_string_char = JSGraphAssembler::StringCharCodeAt(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            receiver_string_position,
        );
        if !(*v8_flags.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to derive a
            // sufficiently precise type here. This is not a soundness problem, but
            // triggers graph verification errors. So we only insert the TypeGuard if
            // necessary.
            k = GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::Unsigned32(),
                k,
            );
        }
        let search_string_char =
            JSGraphAssembler::StringCharCodeAt((*this).this_ as *mut JSGraphAssembler, *(*this).search_string, k);
        let is_equal = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphAssembler::graph((*this).this_ as *const GraphAssembler),
            SimplifiedOperatorBuilder::NumberEqual(JSGraphAssembler::simplified(
                (*this).this_ as *mut JSGraphAssembler,
            )),
            receiver_string_char,
            search_string_char,
        );
        GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<Boolean>(
            (*this).this_ as *mut GraphAssembler,
            is_equal,
            (*this).out,
            JSGraphAssembler::FalseConstant((*this).this_ as *mut JSGraphAssembler),
        );
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceStringPrototypeEndsWith_StringRef(
        this: *mut Self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        let receiver = Self::ReceiverInput(this);
        let mut end_position = Self::ArgumentOrUndefined(this, 1);
        let mut zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let receiver_string = Self::CheckString(this, receiver);
        let mut length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        let search_string_length = StringRef::length(&raw const search_element_string) as i32;
        let clamped_end: TNode_Number = {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
            JSGraphAssembler::SelectIf_Number(
                t_1.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::IsUndefined(this as *mut JSGraphAssembler, end_position),
            );
            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectTrue(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_1.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_f81dc(
                                t_2.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129 {
                                    length: &raw mut length,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_6801f(
                                t_3.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130 {
                                    this_: this,
                                    end_position: &raw mut end_position,
                                    zero: &raw mut zero,
                                    length: &raw mut length,
                                },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        };
        let start = JSGraphAssembler::NumberSubtract(
            this as *mut JSGraphAssembler,
            clamped_end,
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, search_string_length as f64),
        );
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        let search_string_too_long = JSGraphAssembler::NumberLessThan(this as *mut JSGraphAssembler, start, zero);
        GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T::<Boolean>(
            this as *mut GraphAssembler,
            search_string_too_long.to_Node_ptr(),
            &raw mut out,
            branch_hint::kFalse,
            JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler),
        );
        for i in 0..search_string_length {
            let k = JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, i as f64);
            let receiver_string_position = TNode_Number::UncheckedCast(
                GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    Type::UnsignedSmall(),
                    JSGraphAssembler::NumberAdd(this as *mut JSGraphAssembler, k, start),
                )
                .to_Node_ptr(),
            );
            let receiver_string_char = JSGraphAssembler::StringCharCodeAt(
                this as *mut JSGraphAssembler,
                receiver_string,
                receiver_string_position,
            );
            let search_string_char = JSGraph::ConstantNoHole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                *__Cr_optional_15d95::<u16>::__Cr_value_35947(&mut StringRef::GetChar(
                    &raw const search_element_string,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    i as u32,
                )) as f64,
            );
            let is_equal = TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberEqual(JSGraphAssembler::simplified(this as *mut JSGraphAssembler)),
                receiver_string_char,
                search_string_char,
            );
            GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<Boolean>(
                this as *mut GraphAssembler,
                is_equal,
                &raw mut out,
                JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::TrueConstant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129 {
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130 {
    pub this_: *mut JSCallReducerAssembler,
    pub end_position: *mut TNode<Object>,
    pub zero: *mut TNode_Number,
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMin(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberMax(
                (*this).this_ as *mut JSGraphAssembler,
                TNode_Number::new_T::<Smi>(JSCallReducerAssembler::CheckSmi((*this).this_, *(*this).end_position)),
                *(*this).zero,
            ),
            *(*this).length,
        )
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceStringPrototypeEndsWith(this: *mut Self) -> TNode<Boolean> {
        let receiver = Self::ReceiverInput(this);
        let search_string = Self::ArgumentOrUndefined(this, 0);
        let mut end_position = Self::ArgumentOrUndefined(this, 1);
        let mut zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let mut receiver_string = Self::CheckString(this, receiver);
        let mut length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        let mut search_element_string = Self::CheckString(this, search_string);
        let search_string_length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, search_element_string);
        let clamped_end: TNode_Number = {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
            JSGraphAssembler::SelectIf_Number(
                t_1.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::IsUndefined(this as *mut JSGraphAssembler, end_position),
            );
            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectTrue(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_1.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_ecf5e(
                                t_2.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176 {
                                    length: &raw mut length,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_a59ae(
                                t_3.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177 {
                                    this_: this,
                                    end_position: &raw mut end_position,
                                    zero: &raw mut zero,
                                    length: &raw mut length,
                                },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        };
        let mut start =
            JSGraphAssembler::NumberSubtract(this as *mut JSGraphAssembler, clamped_end, search_string_length);
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        let search_string_too_long = JSGraphAssembler::NumberLessThan(this as *mut JSGraphAssembler, start, zero);
        GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T::<Boolean>(
            this as *mut GraphAssembler,
            search_string_too_long.to_Node_ptr(),
            &raw mut out,
            branch_hint::kFalse,
            JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler),
        );
        {
            rt::temp!(t_4, JSCallReducerAssembler_ForBuilder0);
            rt::temp!(t_5, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
            Self::ForZeroUntil(t_4.p(), this, search_string_length);
            JSCallReducerAssembler_ForBuilder0::Do(t_4.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_a3f77(t_5.p(), JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190 { this_: this, start: &raw mut start, receiver_string: &raw mut receiver_string, search_element_string: &raw mut search_element_string, out: &raw mut out });
                t_5.live()
            });
        }
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::TrueConstant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176 {
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177 {
    pub this_: *mut JSCallReducerAssembler,
    pub end_position: *mut TNode<Object>,
    pub zero: *mut TNode_Number,
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMin(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberMax(
                (*this).this_ as *mut JSGraphAssembler,
                TNode_Number::new_T::<Smi>(JSCallReducerAssembler::CheckSmi((*this).this_, *(*this).end_position)),
                *(*this).zero,
            ),
            *(*this).length,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190 {
    pub this_: *mut JSCallReducerAssembler,
    pub start: *mut TNode_Number,
    pub receiver_string: *mut TNode<String_>,
    pub search_element_string: *mut TNode<String_>,
    pub out: *mut GraphAssemblerLabel_1,
}

impl JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        let receiver_string_position = TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::UnsignedSmall(),
                JSGraphAssembler::NumberAdd((*this).this_ as *mut JSGraphAssembler, k, *(*this).start),
            )
            .to_Node_ptr(),
        );
        let receiver_string_char = JSGraphAssembler::StringCharCodeAt(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            receiver_string_position,
        );
        if !(*v8_flags.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to derive a
            // sufficiently precise type here. This is not a soundness problem, but
            // triggers graph verification errors. So we only insert the TypeGuard if
            // necessary.
            k = GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::Unsigned32(),
                k,
            );
        }
        let search_string_char = JSGraphAssembler::StringCharCodeAt(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).search_element_string,
            k,
        );
        let is_equal = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphAssembler::graph((*this).this_ as *const GraphAssembler),
            SimplifiedOperatorBuilder::NumberEqual(JSGraphAssembler::simplified(
                (*this).this_ as *mut JSGraphAssembler,
            )),
            receiver_string_char,
            search_string_char,
        );
        GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<Boolean>(
            (*this).this_ as *mut GraphAssembler,
            is_equal,
            (*this).out,
            JSGraphAssembler::FalseConstant((*this).this_ as *mut JSGraphAssembler),
        );
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceStringPrototypeCharAt_StringRef(this: *mut Self, s: StringRef, index: u32) -> TNode<String_> {
        if StringRef::IsOneByteRepresentation(&raw const s) {
            let elem = StringRef::GetCharAsStringOrUndefined(
                &raw const s,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                index,
            );
            let elem_string: TNode<String_> = if elem.has_value() {
                TNode::<String_>::UncheckedCast(JSGraph::ConstantNoHole_ObjectRef(
                    JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                    elem.compiler_value_const_89a8a(),
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                ))
            } else {
                JSGraphAssembler::EmptyStringConstant(this as *mut JSGraphAssembler)
            };
            elem_string
        } else {
            let length = StringRef::length(&raw const s);
            if index >= length {
                return JSGraphAssembler::EmptyStringConstant(this as *mut JSGraphAssembler);
            }
            let flat = JSHeapBroker::CanonicalPersistentHandle_325::<SeqTwoByteString>(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                FactoryBase::<LocalFactory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_be620(
                    LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(JSGraphAssembler::broker(
                        this as *const JSGraphAssembler,
                    ))) as *mut FactoryBase<LocalFactory>,
                    1,
                    allocation_type::kOld,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
            SeqTwoByteString::SeqTwoByteStringSet(
                flat.internal_op_arrow_const_e867b().op_arrow(),
                0,
                *__Cr_optional_15d95::<u16>::__Cr_value_35947(&mut StringRef::GetChar(
                    &raw const s,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    index,
                )),
            );
            let two_byte_elem = TNode::<String_>::UncheckedCast(JSGraph::HeapConstantNoHole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                Handle::<HeapObject>::new_T_172::<SeqTwoByteString>(flat),
            ));
            two_byte_elem
        }
    }

    pub unsafe fn ReduceStringPrototypeCharAt(this: *mut Self, speculation_mode: SpeculationMode) -> TNode<String_> {
        let receiver = Self::ReceiverInput(this);
        let index = Self::ArgumentOrZeroIfUndefined(this, 0);
        let mut receiver_string = Self::CheckString(this, receiver);
        let mut length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        if speculation_mode == speculation_mode::kDisallowBoundsCheckSpeculation {
            let mut index_smi = TNode_Number::new_T::<Smi>(Self::CheckSmi(this, index));
            return {
                rt::temp!(t_1, JSGraphAssembler_IfBuilder1<String_, Boolean>);
                rt::temp!(t_2, __Cr_function_7c2b3<TNode<String_>>);
                rt::temp!(t_3, __Cr_function_7c2b3<TNode<String_>>);
                JSGraphAssembler::SelectIf_String_(
                    t_1.p(),
                    this as *mut JSGraphAssembler,
                    JSGraphAssembler::NumberLessThan(
                        this as *mut JSGraphAssembler,
                        index_smi,
                        JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                    ),
                );
                JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Value_7bb47::<
                    { PhiMachineRepresentationOf_String_ },
                >(JSGraphAssembler_IfBuilder1::<String_, Boolean>::ExpectFalse(
                    JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Else_function_fn_ref_684f9(
                        JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Then_function_fn_ref_3bcb6(
                            t_1.live(),
                            {
                                __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_97ad4(
                                    t_2.p(),
                                    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252 { this_: this },
                                );
                                t_2.live()
                            },
                        ),
                        {
                            __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_588fb(
                                t_3.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253 {
                                    this_: this,
                                    index_smi: &raw mut index_smi,
                                    length: &raw mut length,
                                    receiver_string: &raw mut receiver_string,
                                },
                            );
                            t_3.live()
                        },
                    ),
                ))
            };
        }
        let bounded_index = Self::CheckBounds(this, index, length, <Flags<u8>>::base_new_c7c33());
        JSGraphAssembler::StringFromSingleCharCode(
            this as *mut JSGraphAssembler,
            TNode_Number::UncheckedCast(JSGraphAssembler::StringCharCodeAt(
                this as *mut JSGraphAssembler,
                receiver_string,
                bounded_index,
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::EmptyStringConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253 {
    pub this_: *mut JSCallReducerAssembler,
    pub index_smi: *mut TNode_Number,
    pub length: *mut TNode_Number,
    pub receiver_string: *mut TNode<String_>,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<String_, Boolean>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<String_>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<String_>>);
        JSGraphAssembler::SelectIf_String_(
            t_1.p(),
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberLessThan(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).index_smi,
                *(*this).length,
            ),
        );
        JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_String_ }>(
            JSGraphAssembler_IfBuilder1::<String_, Boolean>::ExpectTrue(
                JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Else_function_fn_ref_684f9(
                    JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Then_function_fn_ref_3bcb6(t_1.live(), {
                        __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_e4e56(
                            t_2.p(),
                            JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255 {
                                this_: (*this).this_,
                                receiver_string: (*this).receiver_string,
                                index_smi: (*this).index_smi,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_4241c(
                            t_3.p(),
                            JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261 {
                                this_: (*this).this_,
                            },
                        );
                        t_3.live()
                    },
                ),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String_>,
    pub index_smi: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::StringFromSingleCharCode(
            (*this).this_ as *mut JSGraphAssembler,
            TNode_Number::UncheckedCast(JSGraphAssembler::StringCharCodeAt(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).receiver_string,
                GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::Unsigned32(),
                    *(*this).index_smi,
                ),
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::EmptyStringConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceStringPrototypeCharCodeAt(this: *mut Self, speculation_mode: SpeculationMode) -> TNode_Number {
        let receiver = Self::ReceiverInput(this);
        let index = Self::ArgumentOrZeroIfUndefined(this, 0);
        let mut receiver_string = Self::CheckString(this, receiver);
        let mut length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        if speculation_mode == speculation_mode::kDisallowBoundsCheckSpeculation {
            let mut index_smi = TNode_Number::new_T::<Smi>(Self::CheckSmi(this, index));
            return {
                rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
                rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
                rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
                JSGraphAssembler::SelectIf_Number(
                    t_1.p(),
                    this as *mut JSGraphAssembler,
                    JSGraphAssembler::NumberLessThan(
                        this as *mut JSGraphAssembler,
                        index_smi,
                        JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                    ),
                );
                JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectFalse(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(
                                t_1.live(),
                                {
                                    __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_adffc(
                                        t_2.p(),
                                        JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286 {
                                            this_: this,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            {
                                __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_f024c(
                                    t_3.p(),
                                    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287 {
                                        this_: this,
                                        index_smi: &raw mut index_smi,
                                        length: &raw mut length,
                                        receiver_string: &raw mut receiver_string,
                                    },
                                );
                                t_3.live()
                            },
                        ),
                    ),
                )
            };
        }
        let bounded_index = Self::CheckBounds(this, index, length, <Flags<u8>>::base_new_c7c33());
        TNode_Number::UncheckedCast(JSGraphAssembler::StringCharCodeAt(
            this as *mut JSGraphAssembler,
            receiver_string,
            bounded_index,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NaNConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287 {
    pub this_: *mut JSCallReducerAssembler,
    pub index_smi: *mut TNode_Number,
    pub length: *mut TNode_Number,
    pub receiver_string: *mut TNode<String_>,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
        JSGraphAssembler::SelectIf_Number(
            t_1.p(),
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberLessThan(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).index_smi,
                *(*this).length,
            ),
        );
        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
            JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectTrue(
                JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_1.live(), {
                        __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_4a057(
                            t_2.p(),
                            JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289 {
                                this_: (*this).this_,
                                receiver_string: (*this).receiver_string,
                                index_smi: (*this).index_smi,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_7b85e(
                            t_3.p(),
                            JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293 {
                                this_: (*this).this_,
                            },
                        );
                        t_3.live()
                    },
                ),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String_>,
    pub index_smi: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        TNode_Number::UncheckedCast(JSGraphAssembler::StringCharCodeAt(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::Unsigned32(),
                *(*this).index_smi,
            ),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NaNConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceStringPrototypeSlice(this: *mut Self) -> TNode<String_> {
        let receiver = Self::ReceiverInput(this);
        let mut receiver_string = Self::CheckString(this, receiver);
        let mut length = JSGraphAssembler::StringLength(this as *mut JSGraphAssembler, receiver_string);
        let start = Self::Argument(this, 0);
        let mut end = Self::ArgumentOrUndefined(this, 1);
        // Special case str.slice(-1) to str.charAt(str.length - 1).
        // This will not hit if the start offset is not known to be the -1 constant
        // during this reduction, nor if the end argument is explicitly rather than
        // implicitly undefined; hopefully in common cases the code will explicitly
        // use the -1 literal.
        if Self::ArgumentCount(this) == 1 {
            let mut m = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(start.to_Node_ptr());
            if FloatMatcher::<f64, 23>::Is_f64_ref(&raw const m, &-1.0) {
                return {
                    rt::temp!(t_1, JSGraphAssembler_IfBuilder1<String_, Boolean>);
                    rt::temp!(t_2, __Cr_function_7c2b3<TNode<String_>>);
                    rt::temp!(t_3, __Cr_function_7c2b3<TNode<String_>>);
                    JSGraphAssembler::SelectIf_String_(
                        t_1.p(),
                        this as *mut JSGraphAssembler,
                        JSGraphAssembler::ReferenceEqual(
                            this as *mut JSGraphAssembler,
                            TNode::<Object>::new_T::<String_>(receiver_string),
                            TNode::<Object>::new_T::<String_>(JSGraphAssembler::EmptyStringConstant(
                                this as *mut JSGraphAssembler,
                            )),
                        ),
                    );
                    JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Value_7bb47::<
                        { PhiMachineRepresentationOf_String_ },
                    >(
                        JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Else_function_fn_ref_684f9(
                            JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Then_function_fn_ref_3bcb6(
                                t_1.live(),
                                {
                                    __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_b7195(
                                        t_2.p(),
                                        JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326 { this_: this },
                                    );
                                    t_2.live()
                                },
                            ),
                            {
                                __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_6a455(
                                    t_3.p(),
                                    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327 {
                                        this_: this,
                                        receiver_string: &raw mut receiver_string,
                                        length: &raw mut length,
                                        m: &raw mut m,
                                    },
                                );
                                t_3.live()
                            },
                        ),
                    )
                };
            }
        }
        let mut start_smi = TNode_Number::new_T::<Smi>(Self::CheckSmi(this, start));
        let mut end_smi: TNode_Number = {
            rt::temp!(t_4, JSGraphAssembler_IfBuilder1_Number_Boolean);
            rt::temp!(t_5, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_6, __Cr_function_7c2b3<TNode_Number>);
            JSGraphAssembler::SelectIf_Number(
                t_4.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::IsUndefined(this as *mut JSGraphAssembler, end),
            );
            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectFalse(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_4.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_c59d8(
                                t_5.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341 {
                                    length: &raw mut length,
                                },
                            );
                            t_5.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_a26b5(
                                t_6.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342 {
                                    this_: this,
                                    end: &raw mut end,
                                },
                            );
                            t_6.live()
                        },
                    ),
                ),
            )
        };
        let mut zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let from_untyped: TNode_Number = {
            rt::temp!(t_7, JSGraphAssembler_IfBuilder1_Number_Boolean);
            rt::temp!(t_8, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_9, __Cr_function_7c2b3<TNode_Number>);
            JSGraphAssembler::SelectIf_Number(
                t_7.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::NumberLessThan(this as *mut JSGraphAssembler, start_smi, zero),
            );
            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectFalse(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_7.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_9c243(
                                t_8.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349 {
                                    this_: this,
                                    length: &raw mut length,
                                    start_smi: &raw mut start_smi,
                                    zero: &raw mut zero,
                                },
                            );
                            t_8.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_7aa90(
                                t_9.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350 {
                                    this_: this,
                                    start_smi: &raw mut start_smi,
                                    length: &raw mut length,
                                },
                            );
                            t_9.live()
                        },
                    ),
                ),
            )
        };
        // {from} is always in non-negative Smi range, but our typer cannot figure
        // that out yet.
        let mut from = Self::TypeGuardUnsignedSmall(
            this,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(from_untyped),
        );
        let to_untyped: TNode_Number = {
            rt::temp!(t_10, JSGraphAssembler_IfBuilder1_Number_Boolean);
            rt::temp!(t_11, __Cr_function_7c2b3<TNode_Number>);
            rt::temp!(t_12, __Cr_function_7c2b3<TNode_Number>);
            JSGraphAssembler::SelectIf_Number(
                t_10.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::NumberLessThan(this as *mut JSGraphAssembler, end_smi, zero),
            );
            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectFalse(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(t_10.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_d4dc4(
                                t_11.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359 {
                                    this_: this,
                                    length: &raw mut length,
                                    end_smi: &raw mut end_smi,
                                    zero: &raw mut zero,
                                },
                            );
                            t_11.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_7adc2(
                                t_12.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360 {
                                    this_: this,
                                    end_smi: &raw mut end_smi,
                                    length: &raw mut length,
                                },
                            );
                            t_12.live()
                        },
                    ),
                ),
            )
        };
        // {to} is always in non-negative Smi range, but our typer cannot figure that
        // out yet.
        let mut to = Self::TypeGuardUnsignedSmall(
            this,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(to_untyped),
        );
        {
            rt::temp!(t_13, JSGraphAssembler_IfBuilder1<String_, Boolean>);
            rt::temp!(t_14, __Cr_function_7c2b3<TNode<String_>>);
            rt::temp!(t_15, __Cr_function_7c2b3<TNode<String_>>);
            JSGraphAssembler::SelectIf_String_(
                t_13.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::NumberLessThan(
                    this as *mut JSGraphAssembler,
                    TNode_Number::new_T::<Smi>(from),
                    TNode_Number::new_T::<Smi>(to),
                ),
            );
            JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Value_7bb47::<
                { PhiMachineRepresentationOf_String_ },
            >(JSGraphAssembler_IfBuilder1::<String_, Boolean>::ExpectTrue(
                JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Else_function_fn_ref_684f9(
                    JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_Then_function_fn_ref_3bcb6(
                        t_13.live(),
                        {
                            __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_ac414(
                                t_14.p(),
                                JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368 {
                                    this_: this,
                                    receiver_string: &raw mut receiver_string,
                                    from: &raw mut from,
                                    to: &raw mut to,
                                },
                            );
                            t_14.live()
                        },
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<String_>>::__Cr_ctor_Lambda_void_Lambda_647_8a402(
                            t_15.p(),
                            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369 { this_: this },
                        );
                        t_15.live()
                    },
                ),
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::EmptyStringConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String_>,
    pub length: *mut TNode_Number,
    pub m: *mut FloatMatcher<f64, 23>,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::StringFromSingleCharCode(
            (*this).this_ as *mut JSGraphAssembler,
            TNode_Number::UncheckedCast(JSGraphAssembler::StringCharCodeAt(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).receiver_string,
                GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::Unsigned32(),
                    JSGraphAssembler::NumberAdd(
                        (*this).this_ as *mut JSGraphAssembler,
                        *(*this).length,
                        TNode_Number::UncheckedCast((*(*this).m).base.base.node()),
                    ),
                ),
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341 {
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342 {
    pub this_: *mut JSCallReducerAssembler,
    pub end: *mut TNode<Object>,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        JSCallReducerAssembler::CheckSmi((*this).this_, *(*this).end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349 {
    pub this_: *mut JSCallReducerAssembler,
    pub length: *mut TNode_Number,
    pub start_smi: *mut TNode_Number,
    pub zero: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMax(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberAdd((*this).this_ as *mut JSGraphAssembler, *(*this).length, *(*this).start_smi),
            *(*this).zero,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350 {
    pub this_: *mut JSCallReducerAssembler,
    pub start_smi: *mut TNode_Number,
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMin((*this).this_ as *mut JSGraphAssembler, *(*this).start_smi, *(*this).length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359 {
    pub this_: *mut JSCallReducerAssembler,
    pub length: *mut TNode_Number,
    pub end_smi: *mut TNode_Number,
    pub zero: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMax(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberAdd((*this).this_ as *mut JSGraphAssembler, *(*this).length, *(*this).end_smi),
            *(*this).zero,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360 {
    pub this_: *mut JSCallReducerAssembler,
    pub end_smi: *mut TNode_Number,
    pub length: *mut TNode_Number,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMin((*this).this_ as *mut JSGraphAssembler, *(*this).end_smi, *(*this).length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String_>,
    pub from: *mut TNode<Smi>,
    pub to: *mut TNode<Smi>,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::StringSubstring(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            TNode_Number::new_T::<Smi>(*(*this).from),
            TNode_Number::new_T::<Smi>(*(*this).to),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        JSGraphAssembler::EmptyStringConstant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceJSCallMathMinMaxWithArrayLike(this: *mut Self, builtin: Builtin) -> TNode<Object> {
        let n = JSCallNodeBase::<999>::compiler_new_Node_ptr_3024e(Self::node_ptr(this));
        let arguments_list = JSCallOrConstructNode::Argument(&raw const n.base, 0);
        rt::local!(call_builtin, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(call_builtin, this as *mut GraphAssembler);
        let mut done = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut done,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        // Check if {arguments_list} is a JSArray.
        GraphAssembler::GotoIf(
            this as *mut GraphAssembler,
            JSGraphAssembler::ObjectIsSmi(this as *mut JSGraphAssembler, arguments_list).to_Node_ptr(),
            call_builtin,
        );
        let arguments_list_map = JSGraphAssembler::LoadField_TNode_HeapObject::<Map>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            TNode::<HeapObject>::UncheckedCast(arguments_list.to_Node_ptr()),
        );
        let arguments_list_instance_type =
            JSGraphAssembler::LoadField_TNode_HeapObject::<internal_Union_e13b5<Smi, HeapNumber>>(
                this as *mut JSGraphAssembler,
                &AccessBuilder::ForMapInstanceType(),
                TNode::<HeapObject>::new_T::<Map>(arguments_list_map),
            );
        let check_instance_type = JSGraphAssembler::NumberEqual(
            this as *mut JSGraphAssembler,
            arguments_list_instance_type,
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, instance_types::JS_ARRAY_TYPE as f64),
        );
        GraphAssembler::GotoIfNot(this as *mut GraphAssembler, check_instance_type.to_Node_ptr(), call_builtin);
        // Check if {arguments_list} has PACKED_DOUBLE_ELEMENTS.
        let arguments_list_elements_kind = Self::LoadMapElementsKind(this, arguments_list_map);
        let check_element_kind = JSGraphAssembler::NumberEqual(
            this as *mut JSGraphAssembler,
            arguments_list_elements_kind,
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, PACKED_DOUBLE_ELEMENTS as f64),
        );
        GraphAssembler::GotoIfNot(this as *mut GraphAssembler, check_element_kind.to_Node_ptr(), call_builtin);
        // If {arguments_list} is a JSArray with PACKED_DOUBLE_ELEMENTS, calculate the
        // result with inlined loop.
        let array_arguments_list = TNode::<JSArray>::UncheckedCast(arguments_list.to_Node_ptr());
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Object>(
            this as *mut GraphAssembler,
            &raw mut done,
            if builtin == builtin::MathMax {
                JSGraphAssembler::DoubleArrayMax(this as *mut JSGraphAssembler, array_arguments_list)
            } else {
                JSGraphAssembler::DoubleArrayMin(this as *mut JSGraphAssembler, array_arguments_list)
            },
        );
        // Otherwise, call BuiltinMathMin/Max as usual.
        GraphAssembler::Bind_0(this as *mut GraphAssembler, call_builtin);
        let call = Self::CopyNode(this);
        let p = JSCallNodeBase::<999>::Parameters(&raw const n);
        // Set SpeculationMode to kDisallowSpeculation to avoid infinite
        // recursion.
        NodeProperties::ChangeOp(
            call.to_Node_ptr(),
            JSOperatorBuilder::CallWithArrayLike(
                JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                speculation_mode::kDisallowSpeculation,
                CallParameters::feedback_relation(p),
            ),
        );
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Object>(this as *mut GraphAssembler, &raw mut done, call);
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut done);
        GraphAssemblerLabel_1::PhiAt_203::<Object>(&raw mut done, 0)
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeAt(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        needs_fallback_builtin_call: bool,
    ) -> TNode<Object> {
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut index = JSCallReducerAssembler::ArgumentOrZeroIfUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut index_num =
            TNode_Number::new_T::<Smi>(JSCallReducerAssembler::CheckSmi(this as *mut JSCallReducerAssembler, index));
        let elements = Self::LoadElements(this, TNode::<JSObject>::new_T::<JSArray>(receiver));
        let receiver_map = TNode::<Map>::UncheckedCast(JSGraphAssembler::LoadField(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            receiver.to_Node_ptr(),
        ));
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        for map in rt::values(ZoneVector::<MapRef>::begin(maps), ZoneVector::<MapRef>::end(maps)) {
            rt::local!(correct_map_label, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(correct_map_label, this as *mut GraphAssembler);
            rt::local!(wrong_map_label, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(wrong_map_label, this as *mut GraphAssembler);
            let is_map_equal = JSGraphAssembler::ReferenceEqual(
                this as *mut JSGraphAssembler,
                TNode::<Object>::new_T::<Map>(receiver_map),
                JSGraphAssembler::Constant(this as *mut JSGraphAssembler, map.base.base),
            );
            GraphAssembler::Branch(
                this as *mut GraphAssembler,
                is_map_equal.to_Node_ptr(),
                correct_map_label,
                wrong_map_label,
            );
            GraphAssembler::Bind_0(this as *mut GraphAssembler, correct_map_label);
            let mut length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(
                this,
                receiver,
                MapRef::elements_kind(&raw const map),
            ));
            // If index is less than 0, then subtract from length.
            let cond = JSGraphAssembler::NumberLessThan(
                this as *mut JSGraphAssembler,
                index_num,
                JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
            );
            // Most common usage should be .at(-1)
            let mut real_index_num: TNode_Number = {
                rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
                rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
                rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
                JSGraphAssembler::SelectIf_Number(t_1.p(), this as *mut JSGraphAssembler, cond);
                JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Number }>(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectTrue(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(
                                t_1.live(),
                                {
                                    __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_a1706(
                                        t_2.p(),
                                        IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451 {
                                            this_: this,
                                            length: &raw mut length,
                                            index_num: &raw mut index_num,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            {
                                __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_d12d9(
                                    t_3.p(),
                                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452 {
                                        index_num: &raw mut index_num,
                                    },
                                );
                                t_3.live()
                            },
                        ),
                    ),
                )
            };
            // Bound checking.
            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Undefined>(
                this as *mut GraphAssembler,
                JSGraphAssembler::NumberLessThan(
                    this as *mut JSGraphAssembler,
                    real_index_num,
                    JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                )
                .to_Node_ptr(),
                &raw mut out,
                JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler),
            );
            GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<Undefined>(
                this as *mut GraphAssembler,
                JSGraphAssembler::NumberLessThan(this as *mut JSGraphAssembler, real_index_num, length).to_Node_ptr(),
                &raw mut out,
                JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler),
            );
            if FlagValues::turbo_typer_hardening.to_bool() {
                real_index_num = JSCallReducerAssembler::CheckBounds(
                    this as *mut JSCallReducerAssembler,
                    TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(real_index_num),
                    length,
                    <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kAbortOnOutOfBounds),
                );
            }
            // Retrieving element at index.
            let mut element = JSGraphAssembler::LoadElement_Object(
                this as *mut JSGraphAssembler,
                &AccessBuilder::ForFixedArrayElement_ElementsKind(MapRef::elements_kind(&raw const map)),
                TNode::<HeapObject>::new_T::<FixedArrayBase>(elements),
                real_index_num,
            );
            if IsHoleyElementsKind(MapRef::elements_kind(&raw const map)) {
                // This case is needed in particular for HOLEY_DOUBLE_ELEMENTS: raw
                // doubles are stored in the FixedDoubleArray, and need to be converted to
                // HeapNumber or to Smi so that this function can return an Object. The
                // automatic converstion performed by
                // RepresentationChanger::GetTaggedRepresentationFor does not handle
                // holes, so we convert manually a potential hole here.
                element = JSCallReducerAssembler::ConvertHoleToUndefined(
                    this as *mut JSCallReducerAssembler,
                    element,
                    MapRef::elements_kind(&raw const map),
                );
            }
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Object>(
                this as *mut GraphAssembler,
                &raw mut out,
                element,
            );
            GraphAssembler::Bind_0(this as *mut GraphAssembler, wrong_map_label);
        }
        if needs_fallback_builtin_call {
            let mut n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(JSCallReducerAssembler::node_ptr(
                this as *const JSCallReducerAssembler,
            ));
            let p = JSCallNodeBase::<997>::Parameters(&raw const n);
            // We set SpeculationMode to kDisallowSpeculation to avoid infinite
            // recursion on the node we're creating (since, after all, it's calling
            // Array.Prototype.at).
            let mut op = JSOperatorBuilder::Call(
                JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                JSCallOrConstructNode::ArityForArgc(1) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                convert_receiver_mode::kNotNullOrUndefined,
                speculation_mode::kDisallowSpeculation,
                call_feedback_relation::kTarget,
            );
            let mut fallback_builtin =
                Node::InputAt(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler), 0);
            let res: TNode<Object> = {
                rt::temp!(t_4, __Cr_function_7c2b3<TNode<Object>>);
                __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_47bba(
                    t_4.p(),
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497 {
                        this_: this,
                        op: &raw mut op,
                        fallback_builtin: &raw mut fallback_builtin,
                        receiver: &raw mut receiver,
                        index: &raw mut index,
                        n: &raw mut n,
                    },
                );
                JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_4.live())
            };
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Object>(this as *mut GraphAssembler, &raw mut out, res);
        } else {
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Undefined>(
                this as *mut GraphAssembler,
                &raw mut out,
                JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Object>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub length: *mut TNode_Number,
    pub index_num: *mut TNode_Number,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberAdd((*this).this_ as *mut JSGraphAssembler, *(*this).length, *(*this).index_num)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452 {
    pub index_num: *mut TNode_Number,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).index_num }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub op: *mut *const Operator,
    pub fallback_builtin: *mut *mut Node,
    pub receiver: *mut TNode<JSArray>,
    pub index: *mut TNode<Object>,
    pub n: *mut JSCallNodeBase<997>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_a757(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                *(*this).op,
                *(*this).fallback_builtin,
                *(*this).receiver,
                *(*this).index,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::ContextInput((*this).this_ as *const JSCallReducerAssembler),
                (*(*this).n).base.base.frame_state(),
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypePush(this: *mut Self, inference: *mut MapInference) -> TNode_Number {
        let num_push_arguments = JSCallReducerAssembler::ArgumentCount(this as *const JSCallReducerAssembler);
        let receiver_maps = MapInference::GetMaps(inference);
        rt::local!(argument_reps, base_SmallVector_fb147<MachineRepresentation, 4>);
        <base_SmallVector_fb147<MachineRepresentation, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(argument_reps);
        let _argument_reps = rt::guard(argument_reps);
        rt::local!(argument_nodes, base_SmallVector_fb147<*mut Node, 4>);
        <base_SmallVector_fb147<*mut Node, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(argument_nodes);
        let _argument_nodes = rt::guard(argument_nodes);
        for i in 0..num_push_arguments {
            <base_SmallVector_fb147<MachineRepresentation, 4>>::base_push_back_T_aa061(
                argument_reps,
                machine_representation::kTagged,
            );
            <base_SmallVector_fb147<*mut Node, 4>>::base_push_back_T_935c9(
                argument_nodes,
                JSCallReducerAssembler::Argument(this as *const JSCallReducerAssembler, i).to_Node_ptr(),
            );
        }
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let receiver_map =
            JSGraphAssembler::LoadMap(this as *mut JSGraphAssembler, TNode::<HeapObject>::new_T::<JSArray>(receiver));
        let mut double_label = rt::room!(GraphAssemblerDynamicLabel);
        {
            rt::temp!(t_1, base_SmallVector_fb147<MachineRepresentation, 4>);
            <base_SmallVector_fb147<MachineRepresentation, 4>>::ctor_SmallVector_MachineRepresentation_4_ref(
                t_1.p(),
                argument_reps,
            );
            GraphAssembler::MakeLabel_e1a6(&raw mut double_label, this as *mut GraphAssembler, t_1.live());
        }
        let _double_label = rt::guard(&raw mut double_label);
        let mut smi_label = rt::room!(GraphAssemblerDynamicLabel);
        {
            rt::temp!(t_2, base_SmallVector_fb147<MachineRepresentation, 4>);
            <base_SmallVector_fb147<MachineRepresentation, 4>>::ctor_SmallVector_MachineRepresentation_4_ref(
                t_2.p(),
                argument_reps,
            );
            GraphAssembler::MakeLabel_e1a6(&raw mut smi_label, this as *mut GraphAssembler, t_2.live());
        }
        let _smi_label = rt::guard(&raw mut smi_label);
        let mut object_label = rt::room!(GraphAssemblerDynamicLabel);
        {
            rt::temp!(t_3, base_SmallVector_fb147<MachineRepresentation, 4>);
            <base_SmallVector_fb147<MachineRepresentation, 4>>::ctor_SmallVector_MachineRepresentation_4_ref(
                t_3.p(),
                argument_reps,
            );
            GraphAssembler::MakeLabel_e1a6(&raw mut object_label, this as *mut GraphAssembler, t_3.live());
        }
        let _object_label = rt::guard(&raw mut object_label);
        let mut i: usize = 0;
        while i < (*receiver_maps).size::<ObjectData>() {
            let map = (*receiver_maps).op_index(i);
            let kind = MapRef::elements_kind(&raw const map);
            if i < (*receiver_maps).size::<ObjectData>().wrapping_sub(1) {
                let is_map_equal = JSGraphAssembler::ReferenceEqual(
                    this as *mut JSGraphAssembler,
                    TNode::<Object>::new_T::<Map>(receiver_map),
                    JSGraphAssembler::Constant(this as *mut JSGraphAssembler, map.base.base),
                );
                if IsDoubleElementsKind(kind) {
                    {
                        rt::temp!(t_4, base_SmallVector_fb147<*mut Node, 4>);
                        GraphAssembler::GotoIf_SmallVector_Node_ptr_4(
                            this as *mut GraphAssembler,
                            is_map_equal.to_Node_ptr(),
                            &raw mut double_label,
                            {
                                <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                                    t_4.p(),
                                    argument_nodes,
                                );
                                t_4.live()
                            },
                        );
                    }
                } else if IsSmiElementsKind(kind) {
                    {
                        rt::temp!(t_5, base_SmallVector_fb147<*mut Node, 4>);
                        GraphAssembler::GotoIf_SmallVector_Node_ptr_4(
                            this as *mut GraphAssembler,
                            is_map_equal.to_Node_ptr(),
                            &raw mut smi_label,
                            {
                                <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                                    t_5.p(),
                                    argument_nodes,
                                );
                                t_5.live()
                            },
                        );
                    }
                } else {
                    {
                        rt::temp!(t_6, base_SmallVector_fb147<*mut Node, 4>);
                        GraphAssembler::GotoIf_SmallVector_Node_ptr_4(
                            this as *mut GraphAssembler,
                            is_map_equal.to_Node_ptr(),
                            &raw mut object_label,
                            {
                                <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                                    t_6.p(),
                                    argument_nodes,
                                );
                                t_6.live()
                            },
                        );
                    }
                }
            } else if IsDoubleElementsKind(kind) {
                {
                    rt::temp!(t_7, base_SmallVector_fb147<*mut Node, 4>);
                    <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                        t_7.p(),
                        argument_nodes,
                    );
                    GraphAssembler::Goto_SmallVector_Node_ptr_4(
                        this as *mut GraphAssembler,
                        &raw mut double_label,
                        t_7.live(),
                    );
                }
            } else if IsSmiElementsKind(kind) {
                {
                    rt::temp!(t_8, base_SmallVector_fb147<*mut Node, 4>);
                    <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                        t_8.p(),
                        argument_nodes,
                    );
                    GraphAssembler::Goto_SmallVector_Node_ptr_4(
                        this as *mut GraphAssembler,
                        &raw mut smi_label,
                        t_8.live(),
                    );
                }
            } else {
                {
                    rt::temp!(t_9, base_SmallVector_fb147<*mut Node, 4>);
                    <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                        t_9.p(),
                        argument_nodes,
                    );
                    GraphAssembler::Goto_SmallVector_Node_ptr_4(
                        this as *mut GraphAssembler,
                        &raw mut object_label,
                        t_9.live(),
                    );
                }
            }
            i += 1;
        }
        let mut return_label = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut return_label,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        let build_array_push = IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypePush_Lambda {
            this_: this,
            receiver: &raw mut receiver,
            num_push_arguments: &raw const num_push_arguments,
            return_label: &raw mut return_label,
        };
        if GraphAssemblerDynamicLabel::IsUsed(&raw const double_label) {
            GraphAssembler::Bind_4294967295(this as *mut GraphAssembler, &raw mut double_label);
            rt::local!(push_arguments, base_SmallVector_fb147<*mut Node, 1>);
            <base_SmallVector_fb147<*mut Node, 1>>::ctor_usize_T::<{ base_kInlineSize_d423a }>(
                push_arguments,
                num_push_arguments as usize,
                rt::zeroed!(allocator<*mut Node>),
            );
            let _push_arguments = rt::guard(push_arguments);
            for i in 0..num_push_arguments {
                let mut value = JSCallReducerAssembler::CheckNumber(
                    this as *mut JSCallReducerAssembler,
                    TNode::<Object>::UncheckedCast(GraphAssemblerDynamicLabel::compiler_PhiAt_usize_97fde(
                        &raw mut double_label,
                        i as usize,
                    )),
                )
                .to_Node_ptr();
                // Make sure we do not store signaling NaNs into double arrays.
                value = GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        GraphAssembler::graph(this as *const GraphAssembler),
                        SimplifiedOperatorBuilder::NumberSilenceNaN(
                            JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                            silence_nan_mode::kSilenceUndefined,
                        ),
                        value,
                    ),
                )
                .to_Node_ptr();
                *<base_SmallVector_fb147<*mut Node, 1>>::op_index(push_arguments, i as usize) = value;
            }
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypePush_Lambda::call(
                &raw const build_array_push,
                PACKED_DOUBLE_ELEMENTS,
                push_arguments,
            );
        }
        if GraphAssemblerDynamicLabel::IsUsed(&raw const smi_label) {
            GraphAssembler::Bind_4294967295(this as *mut GraphAssembler, &raw mut smi_label);
            rt::local!(push_arguments, base_SmallVector_fb147<*mut Node, 4>);
            <base_SmallVector_fb147<*mut Node, 4>>::ctor_usize_T::<{ base_kInlineSize_b0ac7 }>(
                push_arguments,
                num_push_arguments as usize,
                rt::zeroed!(allocator<*mut Node>),
            );
            let _push_arguments_2 = rt::guard(push_arguments);
            for i in 0..num_push_arguments {
                let mut value = JSCallReducerAssembler::CheckSmi(
                    this as *mut JSCallReducerAssembler,
                    TNode::<Object>::UncheckedCast(GraphAssemblerDynamicLabel::compiler_PhiAt_usize_97fde(
                        &raw mut smi_label,
                        i as usize,
                    )),
                )
                .to_Node_ptr();
                *<base_SmallVector_fb147<*mut Node, 4>>::op_index(push_arguments, i as usize) = value;
            }
            {
                rt::temp!(t_10, base_SmallVector_fb147<*mut Node, 4>);
                <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
                    t_10.p(),
                    push_arguments,
                );
                GraphAssembler::Goto_SmallVector_Node_ptr_4(
                    this as *mut GraphAssembler,
                    &raw mut object_label,
                    t_10.live(),
                );
            }
        }
        if GraphAssemblerDynamicLabel::IsUsed(&raw const object_label) {
            GraphAssembler::Bind_4294967295(this as *mut GraphAssembler, &raw mut object_label);
            rt::local!(push_arguments, base_SmallVector_fb147<*mut Node, 1>);
            <base_SmallVector_fb147<*mut Node, 1>>::ctor_usize_T::<{ base_kInlineSize_d423a }>(
                push_arguments,
                num_push_arguments as usize,
                rt::zeroed!(allocator<*mut Node>),
            );
            let _push_arguments_3 = rt::guard(push_arguments);
            for i in 0..num_push_arguments {
                *<base_SmallVector_fb147<*mut Node, 1>>::op_index(push_arguments, i as usize) =
                    GraphAssemblerDynamicLabel::compiler_PhiAt_usize_97fde(&raw mut object_label, i as usize);
            }
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypePush_Lambda::call(
                &raw const build_array_push,
                PACKED_ELEMENTS,
                push_arguments,
            );
        }
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut return_label);
        TNode_Number::UncheckedCast(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut return_label, 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypePush_Lambda {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub receiver: *mut TNode<JSArray>,
    pub num_push_arguments: *const i32,
    pub return_label: *mut GraphAssemblerLabel_1,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypePush_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        kind: ElementsKind,
        push_arguments: *mut base_SmallVector_fb147<*mut Node, 1>,
    ) {
        // Only support PACKED_ELEMENTS and PACKED_DOUBLE_ELEMENTS, as "markers" of
        // what the elements array is (a FixedArray or FixedDoubleArray).
        // Load the "length" property of the {receiver}.
        let length = IteratingArrayBuiltinReducerAssembler::LoadJSArrayLength((*this).this_, *(*this).receiver, kind);
        let mut return_value = TNode_Number::new_T::<Smi>(length);
        // Check if we have any {values} to push.
        if *(*this).num_push_arguments > 0 {
            // Compute the resulting "length" of the {receiver}.
            return_value = JSGraphAssembler::NumberAdd(
                (*this).this_ as *mut JSGraphAssembler,
                TNode_Number::new_T::<Smi>(length),
                JSGraphAssembler::NumberConstant(
                    (*this).this_ as *mut JSGraphAssembler,
                    *(*this).num_push_arguments as f64,
                ),
            );
            let new_length = return_value;
            // Load the elements backing store of the {receiver}.
            let mut elements = IteratingArrayBuiltinReducerAssembler::LoadElements(
                (*this).this_,
                TNode::<JSObject>::new_T::<JSArray>(*(*this).receiver),
            );
            let elements_length =
                IteratingArrayBuiltinReducerAssembler::LoadFixedArrayBaseLength((*this).this_, elements);
            elements = JSGraphAssembler::MaybeGrowFastElements(
                (*this).this_ as *mut JSGraphAssembler,
                kind,
                JSCallReducerAssembler::feedback((*this).this_ as *const JSCallReducerAssembler),
                *(*this).receiver,
                elements,
                JSGraphAssembler::NumberAdd(
                    (*this).this_ as *mut JSGraphAssembler,
                    TNode_Number::new_T::<Smi>(length),
                    JSGraphAssembler::NumberConstant(
                        (*this).this_ as *mut JSGraphAssembler,
                        (*(*this).num_push_arguments).wrapping_sub(1) as f64,
                    ),
                ),
                TNode_Number::new_T::<Smi>(elements_length),
            );
            // Update the JSArray::length field. Since this is observable,
            // there must be no other check after this.
            IteratingArrayBuiltinReducerAssembler::StoreJSArrayLength(
                (*this).this_,
                *(*this).receiver,
                new_length,
                kind,
            );
            // Append the {values} to the {elements}.
            for i in 0..*(*this).num_push_arguments {
                IteratingArrayBuiltinReducerAssembler::StoreFixedArrayBaseElement(
                    (*this).this_,
                    elements,
                    JSGraphAssembler::NumberAdd(
                        (*this).this_ as *mut JSGraphAssembler,
                        TNode_Number::new_T::<Smi>(length),
                        JSGraphAssembler::NumberConstant((*this).this_ as *mut JSGraphAssembler, i as f64),
                    ),
                    TNode::<Object>::UncheckedCast(*<base_SmallVector_fb147<*mut Node, 1>>::op_index(
                        push_arguments,
                        i as usize,
                    )),
                    kind,
                );
            }
        }
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
            (*this).this_ as *mut GraphAssembler,
            (*this).return_label,
            return_value,
        );
    }
}

// ---- Array.prototype.sort inline insertion sort
// --------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub comparefn: TNode<Object>,
    pub temp_array: TNode<Object>,
    pub original_length: TNode<Object>,
}

/// Deopt frame states for the inlined sort.  Continuations feed the
/// temp_array snapshot to the generic PowerSort tail, preserving the spec's
/// _items_ snapshot semantics across deopts (ECMA-262 23.1.3.30).
pub unsafe fn SortContinueFromSnapshotEagerFrameState(params: *const SortFrameStateParams) -> FrameState {
    let mut checkpoint_params: [*mut Node; 4] = [
        (*params).receiver.to_Node_ptr(),
        (*params).comparefn.to_Node_ptr(),
        (*params).temp_array.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArraySortContinueFromSnapshotEagerDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

pub unsafe fn SortContinueFromSnapshotLazyFrameState(params: *const SortFrameStateParams) -> FrameState {
    let mut checkpoint_params: [*mut Node; 4] = [
        (*params).receiver.to_Node_ptr(),
        (*params).comparefn.to_Node_ptr(),
        (*params).temp_array.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArraySortContinueFromSnapshotLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

// ---- Array.prototype.forEach
// --------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn ForEachLoopLazyFrameState(params: *const ForEachFrameStateParams, k: TNode<Object>) -> FrameState {
    let builtin = builtin::ArrayForEachLoopLazyDeoptContinuation;
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn ForEachLoopEagerFrameState(params: *const ForEachFrameStateParams, k: TNode<Object>) -> FrameState {
    let builtin = builtin::ArrayForEachLoopEagerDeoptContinuation;
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeForEach(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        let mut frame_state_params = ForEachFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::new_T::<JSArray>(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
        };
        JSCallReducerAssembler::ThrowIfNotCallable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            ForEachLoopLazyFrameState(
                &raw const frame_state_params,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraphAssembler::ZeroConstant(
                    this as *mut JSGraphAssembler,
                )),
            ),
        );
        {
            rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
            JSCallReducerAssembler::ForZeroUntil(t_1.p(), this as *mut JSCallReducerAssembler, original_length);
            JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_f2293(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda { this_: this, frame_state_params: &raw mut frame_state_params, inference: &raw mut inference, has_stability_dependency: &raw const has_stability_dependency, kind: &raw mut kind, receiver: &raw mut receiver, fncallback: &raw mut fncallback, this_arg: &raw mut this_arg });
                t_2.live()
            });
        }
        TNode::<Object>::new_T::<Undefined>(JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut ForEachFrameStateParams,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            ForEachLoopEagerFrameState(
                (*this).frame_state_params,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            ),
        );
        // Deopt if the map has changed during the iteration.
        JSCallReducerAssembler::MaybeInsertMapChecks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        rt::local!(continue_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(continue_label, (*this).this_ as *mut GraphAssembler);
        element =
            IteratingArrayBuiltinReducerAssembler::MaybeSkipHole((*this).this_, element, *(*this).kind, continue_label);
        let next_k = JSGraphAssembler::NumberAdd(
            (*this).this_ as *mut JSGraphAssembler,
            k,
            JSGraphAssembler::OneConstant((*this).this_ as *mut JSGraphAssembler),
        );
        JSCallReducerAssembler::JSCall3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
            ForEachLoopLazyFrameState(
                (*this).frame_state_params,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(next_k),
            ),
        );
        GraphAssembler::Goto((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::Bind_0((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeSort(
        this: *mut Self,
        inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        // Inline a small insertion sort directly into the Turbofan graph.
        //
        // Fast path (length <= kMaxInlineSortLength):
        //   1. Copy receiver's elements into a temporary FixedArray (the spec's
        //      _items_ snapshot per ECMA-262 23.1.3.30).
        //   2. Insertion-sort the temp array, calling comparefn for each
        //      comparison.  After each shift, restore the pivot to temp_array[j]
        //      so that the array remains a valid permutation of the original
        //      elements at every cmp call boundary.
        //   3. Copy sorted elements back into the receiver.
        //
        // Slow path (length > kMaxInlineSortLength):
        //   Call Array.prototype.sort with kDisallowSpeculation to prevent
        //   re-reduction.
        //
        // On any deopt the ArraySortContinueFromSnapshot{Eager,Lazy}DeoptContinuation
        // builtins hand temp_array + the original length to the generic PowerSort
        // tail.  This preserves the spec's snapshot semantics across deopts:
        // comparefn side effects on the receiver are overwritten by the writeback
        // and never leak into the final result.
        let mut outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut comparefn = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        // Branch: fast path vs slow path.
        rt::local!(slow_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeDeferredLabel(slow_label, this as *mut GraphAssembler);
        rt::local!(done_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(done_label, this as *mut GraphAssembler);
        // length > kMaxInlineSortSize -> slow path.
        GraphAssembler::GotoIf(
            this as *mut GraphAssembler,
            JSGraphAssembler::NumberLessThan(
                this as *mut JSGraphAssembler,
                JSGraphAssembler::NumberConstant(
                    this as *mut JSGraphAssembler,
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_kMaxInlineSortSize as f64,
                ),
                original_length,
            )
            .to_Node_ptr(),
            slow_label,
        );
        if FlagValues::turbo_typer_hardening.to_bool() {
            original_length = JSCallReducerAssembler::CheckBounds(
                this as *mut JSCallReducerAssembler,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
                JSGraphAssembler::NumberConstant(
                    this as *mut JSGraphAssembler,
                    (JSArray::kMaxInlineSortLength + 1) as f64,
                ),
                <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kAbortOnOutOfBounds),
            );
        }
        // Fast path: inline insertion sort on a temporary FixedArray.
        {
            // Allocate a temporary FixedArray of kMaxInlineSortSize.  We always
            // allocate the max size so that the allocation is constant-sized.
            let fixed_array_map =
                JSHeapBroker::fixed_array_map(JSGraphAssembler::broker(this as *const JSGraphAssembler));
            let mut ab = AllocationBuilder::new(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                GraphAssembler::effect(this as *const GraphAssembler).base.to_Node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr(),
            );
            rt::check!(
                AllocationBuilder::CanAllocateArray(
                    &raw mut ab,
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_kMaxInlineSortSize,
                    fixed_array_map,
                    allocation_type::kYoung
                ),
                V8_Fatal,
                c"ab.CanAllocateArray(kMaxInlineSortSize, fixed_array_map)"
            );
            AllocationBuilder::AllocateArray(
                &raw mut ab,
                IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_kMaxInlineSortSize,
                fixed_array_map,
                allocation_type::kYoung,
            );
            for k in 0..IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_kMaxInlineSortSize {
                AllocationBuilder::Store(
                    &raw mut ab,
                    &AccessBuilder::ForFixedArraySlot(k as usize, kFullWriteBarrier),
                    JSGraph::ZeroConstant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_Node_ptr(),
                );
            }
            let mut temp_array = TNode::<FixedArray>::UncheckedCast(AllocationBuilder::Finish(&raw mut ab));
            GraphAssembler::InitializeEffectControl(
                this as *mut GraphAssembler,
                temp_array.to_Node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr(),
            );
            // Deopt frame state params: temp_array (the snapshot) and original_length
            // are threaded through every continuation point so the continuation
            // builtin can hand the snapshot to the generic PowerSort tail.
            let frame_state_params = SortFrameStateParams {
                jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                shared,
                context,
                target,
                outer_frame_state,
                receiver: TNode::<Object>::new_T::<JSArray>(receiver),
                comparefn,
                temp_array: TNode::<Object>::new_T::<FixedArray>(temp_array),
                original_length: TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
            };
            // Copy-in: temp_array[k] = elements[k] for k in [0, length).
            // No CheckBounds needed: k in [0, length) and the receiver's length is
            // original_length (no callbacks have run yet).
            let mut element_access = AccessBuilder::ForFixedArrayElement_ElementsKind(kind);
            let mut elements = Self::LoadElements(this, TNode::<JSObject>::new_T::<JSArray>(receiver));
            // For PACKED_ELEMENTS the receiver may contain Undefined values, which
            // CompareArrayElements (ECMA-262 23.1.3.30) special-cases by sorting to
            // the end without invoking the comparator -- semantics the inlined
            // insertion sort cannot implement.  Deopt during the copy-in if we see
            // any; the deopt resumes at the .sort call site and the generic builtin
            // (which compacts Undefineds before sorting) handles it correctly.
            // PACKED_SMI_ELEMENTS cannot hold Undefined, so the check is omitted.
            let check_undefined = !IsSmiElementsKind(kind);
            {
                rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
                rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
                JSCallReducerAssembler::ForZeroUntil(t_1.p(), this as *mut JSCallReducerAssembler, original_length);
                JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                    __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_81294(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842 { this_: this, element_access: &raw mut element_access, elements: &raw mut elements, check_undefined: &raw const check_undefined, temp_array: &raw mut temp_array });
                    t_2.live()
                });
            }
            // Outer loop: for (i = 1; i < length; i++).
            rt::local!(outer_exit, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(outer_exit, this as *mut GraphAssembler);
            {
                rt::local!(outer_scope, GraphAssembler_LoopScope_9);
                GraphAssembler_LoopScope_9::ctor(outer_scope, this as *mut GraphAssembler);
                let _outer_scope = rt::guard(outer_scope);
                let outer_header = GraphAssembler_LoopScope_9::loop_header_label(outer_scope);
                rt::local!(outer_body, GraphAssemblerLabel_0);
                GraphAssembler::MakeLabel(outer_body, this as *mut GraphAssembler);
                GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    outer_header,
                    JSGraphAssembler::OneConstant(this as *mut JSGraphAssembler),
                );
                GraphAssembler::Bind::<1>(this as *mut GraphAssembler, outer_header);
                let mut i = GraphAssemblerLabel_1::PhiAt_203::<internal_Union_e13b5<Smi, HeapNumber>>(outer_header, 0);
                if !(*v8_flags.p()).turbo_loop_variable.to_bool() {
                    // Without loop variable analysis, Turbofan's typer is unable to
                    // derive a sufficiently precise type here. This is not a soundness
                    // problem, but triggers graph verification errors. So we only
                    // insert the TypeGuard if necessary.
                    i = TNode_Number::UncheckedCast(
                        GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                            this as *mut GraphAssembler,
                            Type::UnsignedSmall(),
                            i,
                        )
                        .to_Node_ptr(),
                    );
                }
                GraphAssembler::BranchWithHint(
                    this as *mut GraphAssembler,
                    JSGraphAssembler::NumberLessThan(this as *mut JSGraphAssembler, i, original_length).to_Node_ptr(),
                    outer_body,
                    outer_exit,
                    branch_hint::kNone,
                );
                GraphAssembler::Bind_0(this as *mut GraphAssembler, outer_body);
                // Load pivot = temp_array[i].
                let pivot = JSGraphAssembler::LoadElement_Object(
                    this as *mut JSGraphAssembler,
                    &raw const element_access,
                    TNode::<HeapObject>::new_T::<FixedArray>(temp_array),
                    i,
                );
                // Inner loop: j = i-1 downto 0.
                rt::local!(inner_exit, GraphAssemblerLabel_0);
                GraphAssembler::MakeDeferredLabel(inner_exit, this as *mut GraphAssembler);
                {
                    rt::local!(inner_scope, GraphAssembler_LoopScope_9);
                    GraphAssembler_LoopScope_9::ctor(inner_scope, this as *mut GraphAssembler);
                    let _inner_scope = rt::guard(inner_scope);
                    let inner_header = GraphAssembler_LoopScope_9::loop_header_label(inner_scope);
                    let j_init = JSGraphAssembler::NumberAdd(
                        this as *mut JSGraphAssembler,
                        i,
                        JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, -1.0),
                    );
                    GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
                        this as *mut GraphAssembler,
                        inner_header,
                        j_init,
                    );
                    GraphAssembler::Bind::<1>(this as *mut GraphAssembler, inner_header);
                    let mut j =
                        GraphAssemblerLabel_1::PhiAt_203::<internal_Union_e13b5<Smi, HeapNumber>>(inner_header, 0);
                    if !(*v8_flags.p()).turbo_loop_variable.to_bool() {
                        // Without loop variable analysis, Turbofan's typer is unable to
                        // derive a sufficiently precise type here. This is not a
                        // soundness problem, but triggers graph verification errors. So
                        // we only insert the TypeGuard if necessary.  SignedSmall (not
                        // UnsignedSmall) because j can be -1 transiently before the
                        // j < 0 exit below.
                        j = TNode_Number::UncheckedCast(
                            GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                                this as *mut GraphAssembler,
                                Type::SignedSmall(),
                                j,
                            )
                            .to_Node_ptr(),
                        );
                    }
                    // Exit when j < 0 (pivot belongs at index 0).
                    GraphAssembler::GotoIf_BranchHint(
                        this as *mut GraphAssembler,
                        JSGraphAssembler::NumberLessThan(
                            this as *mut JSGraphAssembler,
                            j,
                            JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                        )
                        .to_Node_ptr(),
                        inner_exit,
                        branch_hint::kNone,
                    );
                    // Load elem = temp_array[j].
                    let elem = JSGraphAssembler::LoadElement_Object(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        TNode::<HeapObject>::new_T::<FixedArray>(temp_array),
                        j,
                    );
                    // Lowering the call can add eager deopts on its inputs, e.g. argument
                    // conversions for an inlined Wasm comparefn.  Earlier comparefn calls
                    // may have had side effects, so these deopts must not resume before
                    // the sort.
                    GraphAssembler::Checkpoint(
                        this as *mut GraphAssembler,
                        SortContinueFromSnapshotEagerFrameState(&raw const frame_state_params),
                    );
                    let comparefn_this = TNode::<Object>::new_T::<Undefined>(JSGraphAssembler::UndefinedConstant(
                        this as *mut JSGraphAssembler,
                    ));
                    let cmp_result = JSCallReducerAssembler::JSCall2(
                        this as *mut JSCallReducerAssembler,
                        comparefn,
                        comparefn_this,
                        pivot,
                        elem,
                        SortContinueFromSnapshotLazyFrameState(&raw const frame_state_params),
                    );
                    // Re-establish dominating frame state after JSCall for
                    // SpeculativeToNumber below.  Hoisting this Checkpoint out of the
                    // loop is unsafe: the JSCall's effect chain wipes the dominating
                    // frame state, and Turboshaft's graph builder DCHECKs that a
                    // dominating frame state exists for SpeculativeToNumber.
                    GraphAssembler::Checkpoint(
                        this as *mut GraphAssembler,
                        SortContinueFromSnapshotEagerFrameState(&raw const frame_state_params),
                    );
                    // Convert comparefn result to a number.
                    let cmp_num = JSCallReducerAssembler::SpeculativeToNumber(
                        this as *mut JSCallReducerAssembler,
                        cmp_result,
                        number_operation_hint::kNumberOrOddball,
                    );
                    // If cmp >= 0: insertion point found; exit.
                    GraphAssembler::GotoIfNot(
                        this as *mut GraphAssembler,
                        JSGraphAssembler::NumberLessThan(
                            this as *mut JSGraphAssembler,
                            cmp_num,
                            JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                        )
                        .to_Node_ptr(),
                        inner_exit,
                    );
                    // cmp < 0: shift elem right: temp_array[j+1] = elem.
                    let gap = JSGraphAssembler::NumberAdd(
                        this as *mut JSGraphAssembler,
                        j,
                        JSGraphAssembler::OneConstant(this as *mut JSGraphAssembler),
                    );
                    JSGraphAssembler::StoreElement(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        temp_array.to_Node_ptr(),
                        gap.to_Node_ptr(),
                        elem.to_Node_ptr(),
                    );
                    // Store pivot at temp_array[j] to keep temp_array a valid
                    // permutation of the original elements at every cmp call boundary.
                    // The next iteration reads temp_array[j-1], so overwriting [j] is
                    // benign; on inner-loop exit pivot is at temp_array[j_exit + 1].
                    JSGraphAssembler::StoreElement(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        temp_array.to_Node_ptr(),
                        j.to_Node_ptr(),
                        pivot.to_Node_ptr(),
                    );
                    // j--
                    GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
                        this as *mut GraphAssembler,
                        inner_header,
                        JSGraphAssembler::NumberAdd(
                            this as *mut JSGraphAssembler,
                            j,
                            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, -1.0),
                        ),
                    );
                }
                GraphAssembler::Bind_0(this as *mut GraphAssembler, inner_exit);
                // i++
                GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    outer_header,
                    JSGraphAssembler::NumberAdd(
                        this as *mut JSGraphAssembler,
                        i,
                        JSGraphAssembler::OneConstant(this as *mut JSGraphAssembler),
                    ),
                );
            }
            GraphAssembler::Bind_0(this as *mut GraphAssembler, outer_exit);
            // Guard: comparefn side effects may have changed the receiver's map or
            // length.  Check once here before the copy-back (the sort loop only
            // touches the temp array, so in-loop checks are unnecessary).
            GraphAssembler::Checkpoint(
                this as *mut GraphAssembler,
                SortContinueFromSnapshotEagerFrameState(&raw const frame_state_params),
            );
            JSCallReducerAssembler::MaybeInsertMapChecks(
                this as *mut JSCallReducerAssembler,
                inference,
                has_stability_dependency,
            );
            let current_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
            JSGraphAssembler::CheckIf(
                this as *mut JSGraphAssembler,
                JSGraphAssembler::NumberEqual(this as *mut JSGraphAssembler, current_length, original_length)
                    .to_Node_ptr(),
                deoptimize_reason::kArrayLengthChanged,
                JSCallReducerAssembler::feedback(this as *const JSCallReducerAssembler),
            );
            // Re-load the elements pointer: comparefn may have grown/shrunk the
            // backing store via push/pop, replacing receiver.elements.  The map and
            // length checks above don't catch a same-length push-then-pop sequence.
            let mut writable_elements = Self::LoadElements(this, TNode::<JSObject>::new_T::<JSArray>(receiver));
            // Ensure the elements backing store isn't COW before we write into it.
            // Array literals share a COW FixedArray; writing back without copying it
            // first would corrupt every other invocation of the literal site.
            // FixedDoubleArray has no COW form, so PACKED_DOUBLE is exempt.
            if IsSmiOrObjectElementsKind(kind) {
                writable_elements = GraphAssembler::AddNode_534::<FixedArrayBase>(
                    this as *mut GraphAssembler,
                    TFGraph::NewNode_Operator_ptr_T_T_Effect_Control_70::<JSArray, FixedArrayBase>(
                        GraphAssembler::graph(this as *const GraphAssembler),
                        SimplifiedOperatorBuilder::EnsureWritableFastElements(JSGraphAssembler::simplified(
                            this as *mut JSGraphAssembler,
                        )),
                        receiver,
                        writable_elements,
                        GraphAssembler::effect(this as *const GraphAssembler),
                        GraphAssembler::control(this as *const GraphAssembler),
                    ),
                );
            }
            // Copy-back: elements[k] = temp_array[k] for k in [0, length).
            {
                rt::temp!(t_3, JSCallReducerAssembler_ForBuilder0);
                rt::temp!(t_4, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
                JSCallReducerAssembler::ForZeroUntil(t_3.p(), this as *mut JSCallReducerAssembler, original_length);
                JSCallReducerAssembler_ForBuilder0::Do(t_3.live(), {
                    __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_52478(t_4.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982 { this_: this, element_access: &raw mut element_access, temp_array: &raw mut temp_array, writable_elements: &raw mut writable_elements, kind: &raw mut kind });
                    t_4.live()
                });
            }
            GraphAssembler::Goto(this as *mut GraphAssembler, done_label);
        }
        // Slow path: call the generic sort builtin.
        GraphAssembler::Bind_0(this as *mut GraphAssembler, slow_label);
        let mut n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        // Use kDisallowSpeculation so JSCallReducer does not re-reduce this
        // call, avoiding infinite recursion.
        let mut op = JSOperatorBuilder::Call(
            JSGraphAssembler::javascript(this as *const JSGraphAssembler),
            JSCallOrConstructNode::ArityForArgc(1) as usize,
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            convert_receiver_mode::kNotNullOrUndefined,
            speculation_mode::kDisallowSpeculation,
            call_feedback_relation::kTarget,
        );
        let mut sort_builtin =
            Node::InputAt(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler), 0);
        {
            rt::temp!(t_5, __Cr_function_7c2b3<TNode<Object>>);
            __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_4066b(
                t_5.p(),
                IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011 {
                    this_: this,
                    op: &raw mut op,
                    sort_builtin: &raw mut sort_builtin,
                    receiver: &raw mut receiver,
                    comparefn: &raw mut comparefn,
                    n: &raw mut n,
                    outer_frame_state: &raw mut outer_frame_state,
                },
            );
            JSGraphAssembler::MayThrow(this as *mut JSGraphAssembler, t_5.live());
        }
        GraphAssembler::Goto(this as *mut GraphAssembler, done_label);
        GraphAssembler::Bind_0(this as *mut GraphAssembler, done_label);
        TNode::<Object>::new_T::<JSArray>(receiver)
    }
}

/// Inline a small insertion sort directly into the Turbofan graph.
///
/// Fast path (length <= kMaxInlineSortLength):
///   1. Copy receiver's elements into a temporary FixedArray (the spec's
///      _items_ snapshot per ECMA-262 23.1.3.30).
///   2. Insertion-sort the temp array, calling comparefn for each
///      comparison.  After each shift, restore the pivot to temp_array[j]
///      so that the array remains a valid permutation of the original
///      elements at every cmp call boundary.
///   3. Copy sorted elements back into the receiver.
///
/// Slow path (length > kMaxInlineSortLength):
///   Call Array.prototype.sort with kDisallowSpeculation to prevent
///   re-reduction.
///
/// On any deopt the ArraySortContinueFromSnapshot{Eager,Lazy}DeoptContinuation
/// builtins hand temp_array + the original length to the generic PowerSort
/// tail.  This preserves the spec's snapshot semantics across deopts:
/// comparefn side effects on the receiver are overwritten by the writeback
/// and never leak into the final result.
pub const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_kMaxInlineSortSize: i32 =
    JSArray::kMaxInlineSortLength;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub element_access: *mut ElementAccess,
    pub elements: *mut TNode<FixedArrayBase>,
    pub check_undefined: *const bool,
    pub temp_array: *mut TNode<FixedArray>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        if !(*v8_flags.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to
            // derive a sufficiently precise type here. This is not a soundness
            // problem, but triggers graph verification errors. So we only
            // insert the TypeGuard if necessary.
            k = TNode_Number::UncheckedCast(
                GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::UnsignedSmall(),
                    k,
                )
                .to_Node_ptr(),
            );
        }
        let element = JSGraphAssembler::LoadElement_Object(
            (*this).this_ as *mut JSGraphAssembler,
            (*this).element_access,
            TNode::<HeapObject>::new_T::<FixedArrayBase>(*(*this).elements),
            k,
        );
        if *(*this).check_undefined {
            JSGraphAssembler::CheckIf(
                (*this).this_ as *mut JSGraphAssembler,
                JSGraphAssembler::BooleanNot(
                    (*this).this_ as *mut JSGraphAssembler,
                    JSGraphAssembler::IsUndefined((*this).this_ as *mut JSGraphAssembler, element).to_Node_ptr(),
                ),
                deoptimize_reason::kHoleOrUndefined,
                JSCallReducerAssembler::feedback((*this).this_ as *const JSCallReducerAssembler),
            );
        }
        JSGraphAssembler::StoreElement(
            (*this).this_ as *mut JSGraphAssembler,
            (*this).element_access,
            (*(*this).temp_array).to_Node_ptr(),
            k.to_Node_ptr(),
            element.to_Node_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub element_access: *mut ElementAccess,
    pub temp_array: *mut TNode<FixedArray>,
    pub writable_elements: *mut TNode<FixedArrayBase>,
    pub kind: *mut ElementsKind,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        if !(*v8_flags.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to
            // derive a sufficiently precise type here. This is not a soundness
            // problem, but triggers graph verification errors. So we only
            // insert the TypeGuard if necessary.
            k = TNode_Number::UncheckedCast(
                GraphAssembler::TypeGuard_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::UnsignedSmall(),
                    k,
                )
                .to_Node_ptr(),
            );
        }
        let val = JSGraphAssembler::LoadElement_Object(
            (*this).this_ as *mut JSGraphAssembler,
            (*this).element_access,
            TNode::<HeapObject>::new_T::<FixedArray>(*(*this).temp_array),
            k,
        );
        IteratingArrayBuiltinReducerAssembler::StoreFixedArrayBaseElement(
            (*this).this_,
            *(*this).writable_elements,
            k,
            val,
            *(*this).kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub op: *mut *const Operator,
    pub sort_builtin: *mut *mut Node,
    pub receiver: *mut TNode<JSArray>,
    pub comparefn: *mut TNode<Object>,
    pub n: *mut JSCallNodeBase<997>,
    pub outer_frame_state: *mut FrameState,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_a757(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                *(*this).op,
                *(*this).sort_builtin,
                *(*this).receiver,
                *(*this).comparefn,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::ContextInput((*this).this_ as *const JSCallReducerAssembler),
                *(*this).outer_frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub direction: ArrayReduceDirection,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
}

pub unsafe fn ReducePreLoopLazyFrameState(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNode_Number,
) -> FrameState {
    let builtin: Builtin = if (*params).direction == array_reduce_direction::kLeft {
        builtin::ArrayReduceLoopLazyDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 4] =
        [receiver.to_Node_ptr(), callback.to_Node_ptr(), k.to_Node_ptr(), original_length.to_Node_ptr()];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn ReducePreLoopEagerFrameState(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    original_length: TNode_Number,
) -> FrameState {
    let builtin: Builtin = if (*params).direction == array_reduce_direction::kLeft {
        builtin::ArrayReducePreLoopEagerDeoptContinuation
    } else {
        builtin::ArrayReduceRightPreLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 3] =
        [receiver.to_Node_ptr(), callback.to_Node_ptr(), original_length.to_Node_ptr()];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

pub unsafe fn ReduceLoopLazyFrameState(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNode_Number,
) -> FrameState {
    let builtin: Builtin = if (*params).direction == array_reduce_direction::kLeft {
        builtin::ArrayReduceLoopLazyDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 4] =
        [receiver.to_Node_ptr(), callback.to_Node_ptr(), k.to_Node_ptr(), original_length.to_Node_ptr()];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn ReduceLoopEagerFrameState(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNode_Number,
    accumulator: TNode<Object>,
) -> FrameState {
    let builtin: Builtin = if (*params).direction == array_reduce_direction::kLeft {
        builtin::ArrayReduceLoopEagerDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        receiver.to_Node_ptr(),
        callback.to_Node_ptr(),
        k.to_Node_ptr(),
        original_length.to_Node_ptr(),
        accumulator.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeReduce(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        direction: ArrayReduceDirection,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut frame_state_params = ReduceFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            direction,
            context,
            target,
            outer_frame_state,
        };
        let mut original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        // Set up variable behavior depending on the reduction kind (left/right).
        let mut step = __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_new_4ac63();
        let _step = rt::guard(&raw mut step);
        let mut cond = __Cr_function_fn_a4b11::__Cr_new_f3680();
        let _cond = rt::guard(&raw mut cond);
        let mut zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        let mut one = JSGraphAssembler::OneConstant(this as *mut JSGraphAssembler);
        let mut k: TNode_Number;
        if direction == array_reduce_direction::kLeft {
            k = zero;
            __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_op_assign_Lambda_void_Lambda_ref_675_2f474(
                &raw mut step,
                &mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119 {
                    this_: this,
                    one: &raw mut one,
                },
            );
            __Cr_function_fn_a4b11::__Cr_op_assign_Lambda_void_Lambda_ref_675_d2109(
                &raw mut cond,
                &mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120 {
                    this_: this,
                    original_length: &raw mut original_length,
                },
            );
        } else {
            k = JSGraphAssembler::NumberSubtract(this as *mut JSGraphAssembler, original_length, one);
            __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_op_assign_Lambda_void_Lambda_ref_675_54672(
                &raw mut step,
                &mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123 {
                    this_: this,
                    one: &raw mut one,
                },
            );
            __Cr_function_fn_a4b11::__Cr_op_assign_Lambda_void_Lambda_ref_675_ed020(
                &raw mut cond,
                &mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124 {
                    this_: this,
                    zero: &raw mut zero,
                },
            );
        }
        JSCallReducerAssembler::ThrowIfNotCallable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            ReducePreLoopLazyFrameState(
                &raw const frame_state_params,
                TNode::<Object>::new_T::<JSArray>(receiver),
                fncallback,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
                original_length,
            ),
        );
        // Set initial accumulator value.
        let accumulator: TNode<Object> = if JSCallReducerAssembler::ArgumentCount(this as *const JSCallReducerAssembler)
            > 1
        {
            JSCallReducerAssembler::Argument(this as *const JSCallReducerAssembler, 1)
        } else {
            // The initial value was not specified by the user. In this case, the first
            // (or last in the case of reduceRight) non-holey value of the array is
            // used. Loop until we find it. If not found, trigger a deopt.
            // TODO(jgruber): The deopt does not seem necessary. Instead we could simply
            // throw the TypeError here from optimized code.
            let mut found_initial_element = rt::room!(GraphAssemblerLabel_2);
            GraphAssembler::MakeLabel_6903(
                &raw mut found_initial_element,
                this as *mut GraphAssembler,
                machine_representation::kTagged,
                machine_representation::kTagged,
            );
            {
                rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
                rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
                JSCallReducerAssembler::Forever(t_1.p(), this as *mut JSCallReducerAssembler, k, &raw const step);
                JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                    __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_0a8e9(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143 { this_: this, frame_state_params: &raw mut frame_state_params, receiver: &raw mut receiver, fncallback: &raw mut fncallback, original_length: &raw mut original_length, cond: &raw mut cond, kind: &raw mut kind, found_initial_element: &raw mut found_initial_element });
                    t_2.live()
                });
            }
            GraphAssembler::Unreachable(this as *mut GraphAssembler); // The loop is exited either by deopt or a jump to below.
            // TODO(jgruber): This manual fiddling with blocks could be avoided by
            // implementing a `break` mechanic for loop builders.
            GraphAssembler::Bind::<2>(this as *mut GraphAssembler, &raw mut found_initial_element);
            k = __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_call_T_const_bc355(
                &raw const step,
                GraphAssemblerLabel_2::PhiAt_203::<internal_Union_e13b5<Smi, HeapNumber>>(
                    &raw mut found_initial_element,
                    0,
                ),
            );
            GraphAssemblerLabel_2::PhiAt_203::<Object>(&raw mut found_initial_element, 1)
        };
        let result: TNode<Object> = {
            rt::temp!(t_3, JSCallReducerAssembler_ForBuilder1);
            rt::temp!(t_4, __Cr_function_fn_667a0);
            JSCallReducerAssembler::For1(
                t_3.p(),
                this as *mut JSCallReducerAssembler,
                k,
                &raw const cond,
                &raw const step,
                accumulator,
            );
            JSCallReducerAssembler_ForBuilder1::Value(JSCallReducerAssembler_ForBuilder1::Do(t_3.live(), {
                __Cr_function_fn_667a0::__Cr_ctor_Lambda_void_Lambda_647_9e3c0(
                    t_4.p(),
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168 {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        original_length: &raw mut original_length,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        step: &raw mut step,
                    },
                );
                t_4.live()
            }))
        };
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub one: *mut TNode_Number,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode_Number {
        JSGraphAssembler::NumberAdd((*this).this_ as *mut JSGraphAssembler, i, *(*this).one)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub original_length: *mut TNode_Number,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode<Boolean> {
        JSGraphAssembler::NumberLessThan((*this).this_ as *mut JSGraphAssembler, i, *(*this).original_length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub one: *mut TNode_Number,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode_Number {
        JSGraphAssembler::NumberSubtract((*this).this_ as *mut JSGraphAssembler, i, *(*this).one)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub zero: *mut TNode_Number,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNode_Number) -> TNode<Boolean> {
        JSGraphAssembler::NumberLessThanOrEqual((*this).this_ as *mut JSGraphAssembler, *(*this).zero, i)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut ReduceFrameStateParams,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub original_length: *mut TNode_Number,
    pub cond: *mut __Cr_function_fn_a4b11,
    pub kind: *mut ElementsKind,
    pub found_initial_element: *mut GraphAssemblerLabel_2,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            ReducePreLoopEagerFrameState(
                (*this).frame_state_params,
                TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
                *(*this).fncallback,
                *(*this).original_length,
            ),
        );
        JSGraphAssembler::CheckIf(
            (*this).this_ as *mut JSGraphAssembler,
            __Cr_function_fn_a4b11::__Cr_call_T_const_bc355((*this).cond, k).to_Node_ptr(),
            deoptimize_reason::kNoInitialElement,
            &FeedbackSource::new(),
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        rt::local!(continue_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(continue_label, (*this).this_ as *mut GraphAssembler);
        GraphAssembler::GotoIf(
            (*this).this_ as *mut GraphAssembler,
            IteratingArrayBuiltinReducerAssembler::HoleCheck((*this).this_, *(*this).kind, element).to_Node_ptr(),
            continue_label,
        );
        GraphAssembler::Goto_TNode_Number_TNode_Object(
            (*this).this_ as *mut GraphAssembler,
            (*this).found_initial_element,
            k,
            JSCallReducerAssembler::TypeGuardNonInternal((*this).this_ as *mut JSCallReducerAssembler, element),
        );
        GraphAssembler::Bind_0((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut ReduceFrameStateParams,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub original_length: *mut TNode_Number,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub step: *mut __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number, accumulator: *mut TNode<Object>) {
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            ReduceLoopEagerFrameState(
                (*this).frame_state_params,
                TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
                *(*this).fncallback,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
                *(*this).original_length,
                *accumulator,
            ),
        );
        // Deopt if the map has changed during the iteration.
        JSCallReducerAssembler::MaybeInsertMapChecks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        let mut continue_label = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut continue_label,
            (*this).this_ as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        element = IteratingArrayBuiltinReducerAssembler::MaybeSkipHole_GraphAssemblerLabel_1_ptr::<Object>(
            (*this).this_,
            element,
            *(*this).kind,
            &raw mut continue_label,
            *accumulator,
        );
        let next_k = __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_call_T_const_bc355((*this).step, k);
        let next_accumulator = JSCallReducerAssembler::JSCall4(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            TNode::<Object>::new_T::<Undefined>(JSGraphAssembler::UndefinedConstant(
                (*this).this_ as *mut JSGraphAssembler,
            )),
            *accumulator,
            element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
            ReduceLoopLazyFrameState(
                (*this).frame_state_params,
                TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
                *(*this).fncallback,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(next_k),
                *(*this).original_length,
            ),
        );
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Object>(
            (*this).this_ as *mut GraphAssembler,
            &raw mut continue_label,
            next_accumulator,
        );
        GraphAssembler::Bind::<1>((*this).this_ as *mut GraphAssembler, &raw mut continue_label);
        *accumulator = GraphAssemblerLabel_1::PhiAt_203::<Object>(&raw mut continue_label, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub a: __Cr_optional_15d95<TNode<JSArray>>,
    pub original_length: TNode<Object>,
}

pub unsafe fn MapPreLoopLazyFrameState(params: *const MapFrameStateParams) -> FrameState {
    let mut checkpoint_params: [*mut Node; 4] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayMapPreLoopLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn MapLoopLazyFrameState(params: *const MapFrameStateParams, k: TNode_Number) -> FrameState {
    let mut checkpoint_params: [*mut Node; 6] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        (*__Cr_optional_15d95::<TNode<JSArray>>::__Cr_op_deref_const_d5249(&raw const (*params).a)).to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayMapLoopLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn MapLoopEagerFrameState(params: *const MapFrameStateParams, k: TNode_Number) -> FrameState {
    let mut checkpoint_params: [*mut Node; 6] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        (*__Cr_optional_15d95::<TNode<JSArray>>::__Cr_op_deref_const_d5249(&raw const (*params).a)).to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayMapLoopEagerDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeMap(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        mut native_context: NativeContextRef,
        array_ctor: ObjectRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 1);
        let mut original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        // If the array length >= kMaxFastArrayLength, then CreateArray
        // will create a dictionary. We should deopt in this case, and make sure
        // not to attempt inlining again.
        original_length = JSCallReducerAssembler::CheckBounds(
            this as *mut JSCallReducerAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
            JSGraphAssembler::NumberConstant(this as *mut JSGraphAssembler, JSArray::kMaxFastArrayLength as f64),
            <Flags<u8>>::base_new_c7c33(),
        );
        // Even though {JSCreateArray} is not marked as {kNoThrow}, we can elide the
        // exceptional projections because it cannot throw with the given
        // parameters.

        // TBD
        let mut frame_state_params = MapFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::new_T::<JSArray>(receiver),
            callback: fncallback,
            this_arg,
            a: __Cr_optional_15d95::<TNode<JSArray>>::__Cr_new_0c043(),
            original_length: TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
        };
        let mut a = JSCallReducerAssembler::CreateArrayNoThrow(
            this as *mut JSCallReducerAssembler,
            JSGraphAssembler::Constant(this as *mut JSGraphAssembler, array_ctor),
            original_length,
            MapPreLoopLazyFrameState(&raw const frame_state_params),
        );
        __Cr_optional_15d95::<TNode<JSArray>>::__Cr_op_assign_T_444_1bbeb(&raw mut frame_state_params.a, a);
        JSCallReducerAssembler::ThrowIfNotCallable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            MapLoopLazyFrameState(
                &raw const frame_state_params,
                JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
            ),
        );
        {
            rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
            JSCallReducerAssembler::ForZeroUntil(t_1.p(), this as *mut JSCallReducerAssembler, original_length);
            JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_fe9a3(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda { this_: this, frame_state_params: &raw mut frame_state_params, inference: &raw mut inference, has_stability_dependency: &raw const has_stability_dependency, kind: &raw mut kind, receiver: &raw mut receiver, fncallback: &raw mut fncallback, this_arg: &raw mut this_arg, native_context: &raw mut native_context, a: &raw mut a });
                t_2.live()
            });
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut MapFrameStateParams,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub native_context: *mut NativeContextRef,
    pub a: *mut TNode<JSArray>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            MapLoopEagerFrameState((*this).frame_state_params, k),
        );
        JSCallReducerAssembler::MaybeInsertMapChecks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        rt::local!(continue_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(continue_label, (*this).this_ as *mut GraphAssembler);
        element =
            IteratingArrayBuiltinReducerAssembler::MaybeSkipHole((*this).this_, element, *(*this).kind, continue_label);
        let v = JSCallReducerAssembler::JSCall3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
            MapLoopLazyFrameState((*this).frame_state_params, k),
        );
        // The array {a} should be HOLEY_SMI_ELEMENTS because we'd only come into
        // this loop if the input array length is non-zero, and "new Array({x > 0})"
        // always produces a HOLEY array.
        let holey_double_map = NativeContextRef::GetInitialJSArrayMap(
            (*this).native_context,
            JSGraphAssembler::broker((*this).this_ as *const JSGraphAssembler),
            HOLEY_DOUBLE_ELEMENTS,
        );
        let holey_map = NativeContextRef::GetInitialJSArrayMap(
            (*this).native_context,
            JSGraphAssembler::broker((*this).this_ as *const JSGraphAssembler),
            HOLEY_ELEMENTS,
        );
        JSGraphAssembler::TransitionAndStoreElement(
            (*this).this_ as *mut JSGraphAssembler,
            holey_double_map,
            holey_map,
            TNode::<HeapObject>::new_T::<JSArray>(*(*this).a),
            k,
            v,
        );
        GraphAssembler::Goto((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::Bind_0((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub a: TNode<JSArray>,
    pub original_length: TNode<Object>,
}

pub unsafe fn FilterLoopLazyFrameState(
    params: *const FilterFrameStateParams,
    k: TNode_Number,
    to: TNode_Number,
    element: TNode<Object>,
) -> FrameState {
    let mut checkpoint_params: [*mut Node; 8] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        (*params).a.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
        element.to_Node_ptr(),
        to.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayFilterLoopLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn FilterLoopEagerPostCallbackFrameState(
    params: *const FilterFrameStateParams,
    k: TNode_Number,
    to: TNode_Number,
    element: TNode<Object>,
    callback_value: TNode<Object>,
) -> FrameState {
    // Note that we are intentionally reusing the
    // Builtin::kArrayFilterLoopLazyDeoptContinuation as an *eager* entry
    // point in this case. This is safe, because re-evaluating a [ToBoolean]
    // coercion is safe.
    let mut checkpoint_params: [*mut Node; 9] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        (*params).a.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
        element.to_Node_ptr(),
        to.to_Node_ptr(),
        callback_value.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayFilterLoopLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

pub unsafe fn FilterLoopEagerFrameState(
    params: *const FilterFrameStateParams,
    k: TNode_Number,
    to: TNode_Number,
) -> FrameState {
    let mut checkpoint_params: [*mut Node; 7] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        (*params).a.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
        to.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayFilterLoopEagerDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeFilter(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 1);
        // The output array is packed (filter doesn't visit holes).
        let mut filtered_kind = GetPackedElementsKind(kind);
        if kind == HOLEY_DOUBLE_ELEMENTS {
            // Array may contain double-encoded undefineds that may be preserved by
            // the filter operation, so the output has to be holey, too.
            // TODO(nicohartmann, 385155404): We can consider starting with a
            // PACKED_DOUBLE_ELEMENTS and only transition to holey, when we actually
            // encounter an undefined.
            filtered_kind = HOLEY_DOUBLE_ELEMENTS;
        }
        let mut a = JSCallReducerAssembler::AllocateEmptyJSArray(
            this as *mut JSCallReducerAssembler,
            filtered_kind,
            native_context,
        );
        let original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        let mut frame_state_params = FilterFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::new_T::<JSArray>(receiver),
            callback: fncallback,
            this_arg,
            a,
            original_length: TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
        };
        // This frame state doesn't ever call the deopt continuation, it's only
        // necessary to specify a continuation in order to handle the exceptional
        // case. We don't have all the values available to completely fill out
        // the checkpoint parameters yet, but that's okay because it'll never be
        // called.
        let zero = JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler);
        JSCallReducerAssembler::ThrowIfNotCallable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            FilterLoopLazyFrameState(
                &raw const frame_state_params,
                zero,
                zero,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(zero),
            ),
        );
        let initial_a_length = zero;
        {
            rt::temp!(t_1, JSCallReducerAssembler_ForBuilder1);
            rt::temp!(t_2, __Cr_function_fn_667a0);
            JSCallReducerAssembler::For1ZeroUntil(
                t_1.p(),
                this as *mut JSCallReducerAssembler,
                original_length,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(initial_a_length),
            );
            JSCallReducerAssembler_ForBuilder1::ValueIsUnused(JSCallReducerAssembler_ForBuilder1::Do(t_1.live(), {
                __Cr_function_fn_667a0::__Cr_ctor_Lambda_void_Lambda_647_6597b(
                    t_2.p(),
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        a: &raw mut a,
                    },
                );
                t_2.live()
            }));
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut FilterFrameStateParams,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub a: *mut TNode<JSArray>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number, a_length_object: *mut TNode<Object>) {
        let a_length = TNode_Number::UncheckedCast((*a_length_object).to_Node_ptr());
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            FilterLoopEagerFrameState((*this).frame_state_params, k, a_length),
        );
        JSCallReducerAssembler::MaybeInsertMapChecks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        let mut continue_label = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut continue_label,
            (*this).this_ as *mut GraphAssembler,
            machine_representation::kTaggedSigned,
        );
        element = IteratingArrayBuiltinReducerAssembler::MaybeSkipHole_GraphAssemblerLabel_1_ptr::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >((*this).this_, element, *(*this).kind, &raw mut continue_label, a_length);
        let v = JSCallReducerAssembler::JSCall3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
            FilterLoopLazyFrameState((*this).frame_state_params, k, a_length, element),
        );
        // We need an eager frame state for right after the callback function
        // returned, just in case an attempt to grow the output array fails.
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            FilterLoopEagerPostCallbackFrameState((*this).frame_state_params, k, a_length, element, v),
        );
        GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<internal_Union_e13b5<Smi, HeapNumber>>(
            (*this).this_ as *mut GraphAssembler,
            JSGraphAssembler::ToBoolean((*this).this_ as *mut JSGraphAssembler, v).to_Node_ptr(),
            &raw mut continue_label,
            a_length,
        );
        // Since the callback returned a trueish value, store the element in a.
        let a_length1 = JSCallReducerAssembler::TypeGuardFixedArrayLength(
            (*this).this_ as *mut JSCallReducerAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(a_length),
        );
        let mut elements = IteratingArrayBuiltinReducerAssembler::LoadElements(
            (*this).this_,
            TNode::<JSObject>::new_T::<JSArray>(*(*this).a),
        );
        elements = JSGraphAssembler::MaybeGrowFastElements(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).kind,
            &FeedbackSource::new(),
            *(*this).a,
            elements,
            a_length1,
            TNode_Number::new_T::<Smi>(IteratingArrayBuiltinReducerAssembler::LoadFixedArrayBaseLength(
                (*this).this_,
                elements,
            )),
        );
        let new_a_length = JSCallReducerAssembler::NumberInc((*this).this_ as *mut JSCallReducerAssembler, a_length1);
        IteratingArrayBuiltinReducerAssembler::StoreJSArrayLength(
            (*this).this_,
            *(*this).a,
            new_a_length,
            *(*this).kind,
        );
        IteratingArrayBuiltinReducerAssembler::StoreFixedArrayBaseElement(
            (*this).this_,
            elements,
            a_length1,
            element,
            *(*this).kind,
        );
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<internal_Union_e13b5<Smi, HeapNumber>>(
            (*this).this_ as *mut GraphAssembler,
            &raw mut continue_label,
            new_a_length,
        );
        GraphAssembler::Bind::<1>((*this).this_ as *mut GraphAssembler, &raw mut continue_label);
        *a_length_object = TNode::<Object>::UncheckedCast(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(
            &raw mut continue_label,
            0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn FindLoopLazyFrameState(
    params: *const FindFrameStateParams,
    k: TNode_Number,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if variant == array_find_variant::kFind {
        builtin::ArrayFindLoopLazyDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn FindLoopEagerFrameState(
    params: *const FindFrameStateParams,
    k: TNode_Number,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if variant == array_find_variant::kFind {
        builtin::ArrayFindLoopEagerDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

pub unsafe fn FindLoopAfterCallbackLazyFrameState(
    params: *const FindFrameStateParams,
    next_k: TNode_Number,
    if_found_value: TNode<Object>,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if variant == array_find_variant::kFind {
        builtin::ArrayFindLoopAfterCallbackLazyDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopAfterCallbackLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 6] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        next_k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
        if_found_value.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeFind(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        mut variant: ArrayFindVariant,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        let mut frame_state_params = FindFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::new_T::<JSArray>(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
        };
        JSCallReducerAssembler::ThrowIfNotCallable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            FindLoopLazyFrameState(
                &raw const frame_state_params,
                JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                variant,
            ),
        );
        let is_find_variant = variant == array_find_variant::kFind;
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        {
            rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
            JSCallReducerAssembler::ForZeroUntil(t_1.p(), this as *mut JSCallReducerAssembler, original_length);
            JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_eed5f(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda { this_: this, frame_state_params: &raw mut frame_state_params, variant: &raw mut variant, inference: &raw mut inference, has_stability_dependency: &raw const has_stability_dependency, kind: &raw mut kind, receiver: &raw mut receiver, is_find_variant: &raw const is_find_variant, fncallback: &raw mut fncallback, this_arg: &raw mut this_arg, out: &raw mut out });
                t_2.live()
            });
        }
        // If the loop completed, the element was not found.
        let if_not_found_value: TNode<Object> = if is_find_variant {
            TNode::<Object>::UncheckedCast(
                JSGraphAssembler::UndefinedConstant(this as *mut JSGraphAssembler).to_Node_ptr(),
            )
        } else {
            TNode::<Object>::UncheckedCast(
                JSGraphAssembler::MinusOneConstant(this as *mut JSGraphAssembler).to_Node_ptr(),
            )
        };
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Object>(
            this as *mut GraphAssembler,
            &raw mut out,
            if_not_found_value,
        );
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Object>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut FindFrameStateParams,
    pub variant: *mut ArrayFindVariant,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub is_find_variant: *const bool,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub out: *mut GraphAssemblerLabel_1,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            FindLoopEagerFrameState((*this).frame_state_params, k, *(*this).variant),
        );
        JSCallReducerAssembler::MaybeInsertMapChecks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        if IsHoleyElementsKind(*(*this).kind) {
            element = JSCallReducerAssembler::ConvertHoleToUndefined(
                (*this).this_ as *mut JSCallReducerAssembler,
                element,
                *(*this).kind,
            );
        }
        let if_found_value: TNode<Object> = if *(*this).is_find_variant {
            element
        } else {
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k)
        };
        let next_k = JSCallReducerAssembler::NumberInc((*this).this_ as *mut JSCallReducerAssembler, k);
        // The callback result states whether the desired element was found.
        let v = JSCallReducerAssembler::JSCall3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
            FindLoopAfterCallbackLazyFrameState((*this).frame_state_params, next_k, if_found_value, *(*this).variant),
        );
        GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Object>(
            (*this).this_ as *mut GraphAssembler,
            JSGraphAssembler::ToBoolean((*this).this_ as *mut JSGraphAssembler, v).to_Node_ptr(),
            (*this).out,
            if_found_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EverySomeFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn EverySomeLoopLazyFrameState(
    params: *const EverySomeFrameStateParams,
    k: TNode_Number,
    variant: ArrayEverySomeVariant,
) -> FrameState {
    let builtin: Builtin = if variant == array_every_some_variant::kEvery {
        builtin::ArrayEveryLoopLazyDeoptContinuation
    } else {
        builtin::ArraySomeLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn EverySomeLoopEagerFrameState(
    params: *const EverySomeFrameStateParams,
    k: TNode_Number,
    variant: ArrayEverySomeVariant,
) -> FrameState {
    let builtin: Builtin = if variant == array_every_some_variant::kEvery {
        builtin::ArrayEveryLoopEagerDeoptContinuation
    } else {
        builtin::ArraySomeLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_Node_ptr(),
        (*params).callback.to_Node_ptr(),
        (*params).this_arg.to_Node_ptr(),
        k.to_Node_ptr(),
        (*params).original_length.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeEverySome(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        mut variant: ArrayEverySomeVariant,
    ) -> TNode<Boolean> {
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::TargetInput(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        let mut frame_state_params = EverySomeFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::new_T::<JSArray>(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(original_length),
        };
        JSCallReducerAssembler::ThrowIfNotCallable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            EverySomeLoopLazyFrameState(
                &raw const frame_state_params,
                JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                variant,
            ),
        );
        let mut out = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut out,
            this as *mut GraphAssembler,
            machine_representation::kTagged,
        );
        {
            rt::temp!(t_1, JSCallReducerAssembler_ForBuilder0);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>);
            JSCallReducerAssembler::ForZeroUntil(t_1.p(), this as *mut JSCallReducerAssembler, original_length);
            JSCallReducerAssembler_ForBuilder0::Do(t_1.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_cfaec(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda { this_: this, frame_state_params: &raw mut frame_state_params, variant: &raw mut variant, inference: &raw mut inference, has_stability_dependency: &raw const has_stability_dependency, kind: &raw mut kind, receiver: &raw mut receiver, fncallback: &raw mut fncallback, this_arg: &raw mut this_arg, out: &raw mut out });
                t_2.live()
            });
        }
        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
            this as *mut GraphAssembler,
            &raw mut out,
            if variant == array_every_some_variant::kEvery {
                JSGraphAssembler::TrueConstant(this as *mut JSGraphAssembler)
            } else {
                JSGraphAssembler::FalseConstant(this as *mut JSGraphAssembler)
            },
        );
        GraphAssembler::Bind::<1>(this as *mut GraphAssembler, &raw mut out);
        GraphAssemblerLabel_1::PhiAt_203::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut EverySomeFrameStateParams,
    pub variant: *mut ArrayEverySomeVariant,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub out: *mut GraphAssemblerLabel_1,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNode_Number) {
        GraphAssembler::Checkpoint(
            (*this).this_ as *mut GraphAssembler,
            EverySomeLoopEagerFrameState((*this).frame_state_params, k, *(*this).variant),
        );
        JSCallReducerAssembler::MaybeInsertMapChecks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t_2 =
            IteratingArrayBuiltinReducerAssembler::SafeLoadElement((*this).this_, *(*this).kind, *(*this).receiver, k);
        tuple_TNode_Number_ref_7f67::op_assign_TNode_Number_TNode_Object_0(
            &mut tie_TNode_Number_TNode_Object(&raw mut k, &raw mut element),
            &raw mut t_2,
        );
        rt::local!(continue_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(continue_label, (*this).this_ as *mut GraphAssembler);
        element =
            IteratingArrayBuiltinReducerAssembler::MaybeSkipHole((*this).this_, element, *(*this).kind, continue_label);
        let v = JSCallReducerAssembler::JSCall3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(k),
            TNode::<Object>::new_T::<JSArray>(*(*this).receiver),
            EverySomeLoopLazyFrameState((*this).frame_state_params, k, *(*this).variant),
        );
        if *(*this).variant == array_every_some_variant::kEvery {
            GraphAssembler::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929::<Boolean>(
                (*this).this_ as *mut GraphAssembler,
                JSGraphAssembler::ToBoolean((*this).this_ as *mut JSGraphAssembler, v).to_Node_ptr(),
                (*this).out,
                JSGraphAssembler::FalseConstant((*this).this_ as *mut JSGraphAssembler),
            );
        } else {
            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Boolean>(
                (*this).this_ as *mut GraphAssembler,
                JSGraphAssembler::ToBoolean((*this).this_ as *mut JSGraphAssembler, v).to_Node_ptr(),
                (*this).out,
                JSGraphAssembler::TrueConstant((*this).this_ as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::Goto((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::Bind_0((*this).this_ as *mut GraphAssembler, continue_label);
    }
}

pub unsafe fn GetCallableForArrayIndexOfIncludes(
    variant: ArrayIndexOfIncludesVariant,
    elements_kind: ElementsKind,
    isolate: *mut Isolate,
) -> Callable {
    if variant == array_index_of_includes_variant::kIndexOf {
        match elements_kind {
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIndexOfSmi),
            PACKED_ELEMENTS | HOLEY_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIndexOfSmiOrObject),
            PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIndexOfPackedDoubles),
            _ => Builtins::CallableFor(isolate, builtin::ArrayIndexOfHoleyDoubles),
        }
    } else {
        match elements_kind {
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIncludesSmi),
            PACKED_ELEMENTS | HOLEY_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIncludesSmiOrObject),
            PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIncludesPackedDoubles),
            _ => Builtins::CallableFor(isolate, builtin::ArrayIncludesHoleyDoubles),
        }
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn ReduceArrayPrototypeIndexOfIncludes(
        this: *mut Self,
        kind: ElementsKind,
        variant: ArrayIndexOfIncludesVariant,
    ) -> TNode<Object> {
        let context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let receiver = JSCallReducerAssembler::ReceiverInputAs::<JSArray>(this as *const JSCallReducerAssembler);
        let search_element = JSCallReducerAssembler::ArgumentOrUndefined(this as *mut JSCallReducerAssembler, 0);
        let mut from_index = JSCallReducerAssembler::ArgumentOrZeroIfUndefined(this as *mut JSCallReducerAssembler, 1);
        // TODO(jgruber): This currently only reduces to a stub call. Create a full
        // reduction (similar to other higher-order array builtins) instead of
        // lowering to a builtin call. E.g. Array.p.every and Array.p.some have almost
        // identical functionality.

        let mut length = TNode_Number::new_T::<Smi>(Self::LoadJSArrayLength(this, receiver, kind));
        let elements = Self::LoadElements(this, TNode::<JSObject>::new_T::<JSArray>(receiver));
        let have_from_index = JSCallReducerAssembler::ArgumentCount(this as *const JSCallReducerAssembler) > 1;
        if have_from_index {
            let mut from_index_smi = JSCallReducerAssembler::CheckSmi(this as *mut JSCallReducerAssembler, from_index);
            // If the index is negative, it means the offset from the end and
            // therefore needs to be added to the length. If the result is still
            // negative, it needs to be clamped to 0.
            let cond = JSGraphAssembler::NumberLessThan(
                this as *mut JSGraphAssembler,
                TNode_Number::new_T::<Smi>(from_index_smi),
                JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
            );
            {
                rt::temp!(t_1, JSGraphAssembler_IfBuilder1_Number_Boolean);
                rt::temp!(t_2, __Cr_function_7c2b3<TNode_Number>);
                rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
                JSGraphAssembler::SelectIf_Number(t_1.p(), this as *mut JSGraphAssembler, cond);
                from_index = TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Value_7bb47::<
                        { PhiMachineRepresentationOf_Number },
                    >(JSGraphAssembler_IfBuilder1_Number_Boolean::ExpectFalse(
                        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Else_function_fn_ref_f138f(
                            JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_Then_function_fn_ref_83e53(
                                t_1.live(),
                                {
                                    __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_1d8cd(t_2.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762 { this_: this, length: &raw mut length, from_index_smi: &raw mut from_index_smi });
                                    t_2.live()
                                },
                            ),
                            {
                                __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_aa819(t_3.p(), IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766 { from_index_smi: &raw mut from_index_smi });
                                t_3.live()
                            },
                        ),
                    )),
                );
            }
        }
        JSCallReducerAssembler::Call4(
            this as *mut JSCallReducerAssembler,
            &GetCallableForArrayIndexOfIncludes(
                variant,
                kind,
                JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            ),
            context,
            TNode::<Object>::new_T::<FixedArrayBase>(elements),
            search_element,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(length),
            from_index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub length: *mut TNode_Number,
    pub from_index_smi: *mut TNode<Smi>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberMax(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::NumberAdd(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).length,
                TNode_Number::new_T::<Smi>(*(*this).from_index_smi),
            ),
            JSGraphAssembler::ZeroConstant((*this).this_ as *mut JSGraphAssembler),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766 {
    pub from_index_smi: *mut TNode<Smi>,
}

impl IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> { *(*this).from_index_smi }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseCtorFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub node_ptr: *mut Node,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
}

/// Remnant of old-style JSCallReducer code. Could be ported to graph assembler,
/// but probably not worth the effort.
pub unsafe fn CreateConstructInvokeStubFrameState(
    node: *mut Node,
    outer_frame_state: *mut Node,
    shared: SharedFunctionInfoRef,
    context: *mut Node,
    common: *mut CommonOperatorBuilder,
    graph: *mut TFGraph,
) -> FrameState {
    let state_info = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
        common,
        frame_state_type::kConstructInvokeStub,
        1,
        0,
        0,
        SharedFunctionInfoRef::object(&raw const shared),
        Handle::<BytecodeArray>::new(),
    );
    let op = CommonOperatorBuilder::FrameState(
        common,
        BytecodeOffset::None_(),
        OutputFrameStateCombine::Ignore(),
        state_info,
    );
    let op0 = CommonOperatorBuilder::StateValues(common, 0, SparseInputMask::Dense());
    let node0 = TFGraph::NewNode(graph, op0);
    let mut params = __Cr_vector_Node_ptr_6063a::new();
    let _params = rt::guard(&raw mut params);
    __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(
        &raw mut params,
        Node::InputAt(node, CreateConstructInvokeStubFrameState_kReceiverInputIndex),
    );
    let op_param = CommonOperatorBuilder::StateValues(
        common,
        __Cr_vector_Node_ptr_6063a::size(&raw const params) as i32,
        SparseInputMask::Dense(),
    );
    let params_node = TFGraph::NewNode_i32(
        graph,
        op_param,
        __Cr_vector_Node_ptr_6063a::size(&raw const params) as i32,
        __Cr_vector_Node_ptr_6063a::front(&raw mut params),
        false,
    );
    FrameState::new(TFGraph::NewNode_Node_ptr_8d33(
        graph,
        op,
        params_node,
        node0,
        node0,
        context,
        Node::InputAt(node, CreateConstructInvokeStubFrameState_kTargetInputIndex),
        outer_frame_state,
    ))
}

pub const CreateConstructInvokeStubFrameState_kTargetInputIndex: i32 = 0;

pub const CreateConstructInvokeStubFrameState_kReceiverInputIndex: i32 = 1;

pub unsafe fn PromiseConstructorFrameState(
    params: *const PromiseCtorFrameStateParams,
    common: *mut CommonOperatorBuilder,
    graph: *mut TFGraph,
) -> FrameState {
    CreateConstructInvokeStubFrameState(
        (*params).node_ptr,
        (*params).outer_frame_state.base.base.to_Node_ptr(),
        (*params).shared,
        (*params).context.to_Node_ptr(),
        common,
        graph,
    )
}

pub unsafe fn PromiseConstructorLazyFrameState(
    params: *const PromiseCtorFrameStateParams,
    constructor_frame_state: FrameState,
) -> FrameState {
    // The deopt continuation of this frame state is never called; the frame state
    // is only necessary to obtain the right stack trace.
    let jsgraph = (*params).jsgraph;
    let mut checkpoint_params: [*mut Node; 4] = [
        /* receiver */ JSGraph::UndefinedConstant(jsgraph).to_Node_ptr(),
        /* promise */ JSGraph::UndefinedConstant(jsgraph).to_Node_ptr(),
        /* reject function */ JSGraph::UndefinedConstant(jsgraph).to_Node_ptr(),
        /* exception */ JSGraph::TheHoleConstant(jsgraph).to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        jsgraph,
        (*params).shared,
        builtin::PromiseConstructorLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        constructor_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY,
    )
}

pub unsafe fn PromiseConstructorLazyWithCatchFrameState(
    params: *const PromiseCtorFrameStateParams,
    constructor_frame_state: FrameState,
    promise: TNode<JSPromise>,
    reject: TNode<JSFunction>,
) -> FrameState {
    // This continuation just returns the created promise and takes care of
    // exceptions thrown by the executor.
    let mut checkpoint_params: [*mut Node; 3] = [
        /* receiver */ JSGraph::UndefinedConstant((*params).jsgraph).to_Node_ptr(),
        promise.to_Node_ptr(),
        reject.to_Node_ptr(),
    ];
    CreateJavaScriptBuiltinContinuationFrameState(
        (*params).jsgraph,
        (*params).shared,
        builtin::PromiseConstructorLazyDeoptContinuation,
        (*params).target.to_Node_ptr(),
        (*params).context.to_Node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        rt::len(&raw const checkpoint_params) as i32,
        constructor_frame_state.base.base.to_Node_ptr(),
        continuation_frame_state_mode::LAZY_WITH_CATCH,
    )
}

impl PromiseBuiltinReducerAssembler {
    pub unsafe fn ReducePromiseConstructor(this: *mut Self, native_context: NativeContextRef) -> TNode<Object> {
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let outer_frame_state = JSCallReducerAssembler::FrameStateInput(this as *const JSCallReducerAssembler);
        let mut context = JSCallReducerAssembler::ContextInput(this as *const JSCallReducerAssembler);
        let target = Self::TargetInput(this);
        let mut executor = JSCallOrConstructNode::Argument(&raw const n.base, 0);
        let promise_shared = JSFunctionRef::shared(
            &NativeContextRef::promise_function(
                &raw const native_context,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ),
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        );
        let mut frame_state_params = PromiseCtorFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared: promise_shared,
            node_ptr: JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
            context,
            target,
            outer_frame_state,
        };
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        // For the frame state, we only provide the executor parameter, even if more
        // arguments were passed. This is not observable from JS.
        let mut constructor_frame_state = PromiseConstructorFrameState(
            &raw const frame_state_params,
            GraphAssembler::common(this as *const GraphAssembler),
            GraphAssembler::graph(this as *const GraphAssembler),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder0_Boolean);
            rt::temp!(t_2, __Cr_function_fn_d0930);
            JSGraphAssembler::IfNot(
                t_1.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::ObjectIsCallable(this as *mut JSGraphAssembler, executor),
            );
            JSGraphAssembler_IfBuilder0_Boolean::ExpectTrue(JSGraphAssembler_IfBuilder0_Boolean::Then(t_1.live(), {
                __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_1b5e8(
                    t_2.p(),
                    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887 {
                        this_: this,
                        executor: &raw mut executor,
                        context: &raw mut context,
                        frame_state_params: &raw mut frame_state_params,
                        constructor_frame_state: &raw mut constructor_frame_state,
                    },
                );
                t_2.live()
            }));
        }
        let promise = Self::CreatePromise(this, context);
        // 8. CreatePromiseResolvingFunctions
        // Allocate a promise context for the closures below.
        let promise_context =
            Self::CreateFunctionContext(this, native_context, context, PromiseBuiltins::kPromiseContextLength as i32);
        Self::StoreContextNoCellSlot(
            this,
            promise_context,
            PromiseBuiltins::kPromiseIfNotResolvedSlot as usize,
            TNode::<Object>::new_T::<JSPromise>(promise),
        );
        Self::StoreContextNoCellSlot(
            this,
            promise_context,
            PromiseBuiltins::kDebugEventSlot as usize,
            TNode::<Object>::new_T::<Boolean>(JSGraphAssembler::TrueConstant(this as *mut JSGraphAssembler)),
        );
        // Allocate closures for the resolve and reject cases.
        let resolve_sfi = MakeRef_SharedFunctionInfo(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(JSHeapBroker::isolate(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let mut resolve = Self::CreateClosureFromBuiltinSharedFunctionInfo(this, resolve_sfi, promise_context);
        let reject_sfi = MakeRef_SharedFunctionInfo(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            Factory::promise_capability_default_reject_shared_fun(Isolate::factory(JSHeapBroker::isolate(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let mut reject = Self::CreateClosureFromBuiltinSharedFunctionInfo(this, reject_sfi, promise_context);
        let mut lazy_with_catch_frame_state = PromiseConstructorLazyWithCatchFrameState(
            &raw const frame_state_params,
            constructor_frame_state,
            promise,
            reject,
        );
        // 9. Call executor with both resolving functions.
        // 10a. Call reject if the call to executor threw.
        {
            rt::temp!(t_4, __Cr_function_fn_d0930);
            rt::temp!(t_3, JSCallReducerAssembler_TryCatchBuilder0);
            rt::temp!(t_5, __Cr_function_fn_b4b16);
            JSCallReducerAssembler::Try(t_3.p(), this as *mut JSCallReducerAssembler, {
                __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_9ba63(
                    t_4.p(),
                    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932 {
                        this_: this,
                        executor: &raw mut executor,
                        resolve: &raw mut resolve,
                        reject: &raw mut reject,
                        lazy_with_catch_frame_state: &raw mut lazy_with_catch_frame_state,
                    },
                );
                t_4.live()
            });
            JSCallReducerAssembler_TryCatchBuilder0::Catch(t_3.live(), {
                __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_cad50(
                    t_5.p(),
                    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934 {
                        this_: this,
                        reject: &raw mut reject,
                        lazy_with_catch_frame_state: &raw mut lazy_with_catch_frame_state,
                    },
                );
                t_5.live()
            });
        }
        TNode::<Object>::new_T::<JSPromise>(promise)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887 {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub executor: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
    pub frame_state_params: *mut PromiseCtorFrameStateParams,
    pub constructor_frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::JSCallRuntime2(
            (*this).this_ as *mut JSGraphAssembler,
            Runtime::kThrowTypeError,
            TNode::<Object>::new_T::<Smi>(JSGraphAssembler::SmiConstant(
                (*this).this_ as *mut JSGraphAssembler,
                Smi::internal_FromEnum_T_92_7a213(message_template::kResolverNotAFunction).value(),
            )),
            *(*this).executor,
            *(*this).context,
            PromiseConstructorLazyFrameState((*this).frame_state_params, *(*this).constructor_frame_state),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932 {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub executor: *mut TNode<Object>,
    pub resolve: *mut TNode<JSFunction>,
    pub reject: *mut TNode<JSFunction>,
    pub lazy_with_catch_frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        PromiseBuiltinReducerAssembler::CallPromiseExecutor(
            (*this).this_,
            *(*this).executor,
            *(*this).resolve,
            *(*this).reject,
            *(*this).lazy_with_catch_frame_state,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934 {
    /// Clear pending message since the exception is not going to be rethrown.
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub reject: *mut TNode<JSFunction>,
    pub lazy_with_catch_frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934 {
    #[inline]
    pub unsafe fn call(this: *const Self, exception: TNode<Object>) {
        // Clear pending message since the exception is not going to be rethrown.
        JSGraphAssembler::ClearPendingMessage((*this).this_ as *mut JSGraphAssembler);
        PromiseBuiltinReducerAssembler::CallPromiseReject(
            (*this).this_,
            *(*this).reject,
            exception,
            *(*this).lazy_with_catch_frame_state,
        );
    }
}

impl JSCallReducer {
    pub unsafe fn ReleaseEffectAndControlFromAssembler(
        this: *mut Self,
        gasm: *mut JSCallReducerAssembler,
    ) -> pair<*mut Node, *mut Node> {
        let catch_scope = JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler);
        if JSGraphAssembler_CatchScope::has_handler(catch_scope)
            && JSGraphAssembler_CatchScope::has_exceptional_control_flow(catch_scope)
        {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
            let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
            JSGraphAssembler_CatchScope::MergeExceptionalPaths(
                JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler),
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                JSGraphAssembler::outermost_handler(gasm as *const JSGraphAssembler),
                handler_exception.to_Node_ptr(),
                handler_effect.base.to_Node_ptr(),
                handler_control.base.to_Node_ptr(),
            );
        }
        pair::<*mut Node, *mut Node>::new_Effect_Control_0(
            GraphAssembler::effect(gasm as *const GraphAssembler),
            GraphAssembler::control(gasm as *const GraphAssembler),
        )
    }

    /// The pendant to ReplaceWithValue when using GraphAssembler-based reductions.
    pub unsafe fn ReplaceWithSubgraph(
        this: *mut Self,
        gasm: *mut JSCallReducerAssembler,
        subgraph: *mut Node,
    ) -> Reduction {
        // TODO(jgruber): Consider a less fiddly way of integrating the new subgraph
        // into the outer graph. For instance, the subgraph could be created in
        // complete isolation, and then plugged into the outer graph in one go.
        // Instead of manually tracking IfException nodes, we could iterate the
        // subgraph.

        // Replace the Call node with the newly-produced subgraph.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            JSCallReducerAssembler::node_ptr(gasm),
            subgraph,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
        );
        // Wire exception edges contained in the newly-produced subgraph into the
        // outer graph.
        let catch_scope = JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler);
        if JSGraphAssembler_CatchScope::has_handler(catch_scope)
            && JSGraphAssembler_CatchScope::has_exceptional_control_flow(catch_scope)
        {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
            let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
            JSGraphAssembler_CatchScope::MergeExceptionalPaths(
                JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler),
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                JSGraphAssembler::outermost_handler(gasm as *const JSGraphAssembler),
                handler_exception.to_Node_ptr(),
                handler_effect.base.to_Node_ptr(),
                handler_control.base.to_Node_ptr(),
            );
        }
        AdvancedReducer::Replace(subgraph)
    }

    pub unsafe fn ReduceMathUnary(this: *mut Self, node: *mut Node, op: *const Operator) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceMathUnary(a, op).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    pub unsafe fn ReduceMathBinary(this: *mut Self, node: *mut Node, op: *const Operator) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceMathBinary(a, op).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    /// ES6 section 20.2.2.19 Math.imul ( x, y )
    pub unsafe fn ReduceMathImul(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let mut left = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let mut right = JSCallOrConstructNode::ArgumentOr(
            &raw const n.base,
            1,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraph::ZeroConstant(Self::jsgraph(this))),
        )
        .to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        left = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    Self::simplified(this),
                    number_operation_hint::kNumberOrOddball,
                    CallParameters::feedback(p),
                ),
                left,
                effect,
                control,
            ),
        );
        right = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    Self::simplified(this),
                    number_operation_hint::kNumberOrOddball,
                    CallParameters::feedback(p),
                ),
                right,
                effect,
                control,
            ),
        );
        left = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberToUint32(Self::simplified(this)),
            left,
        );
        right = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberToUint32(Self::simplified(this)),
            right,
        );
        let value = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberImul(Self::simplified(this)),
            left,
            right,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 20.2.2.11 Math.clz32 ( x )
    pub unsafe fn ReduceMathClz32(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::ConstantNoHole(Self::jsgraph(this), 32.0);
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let mut input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        input = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    Self::simplified(this),
                    number_operation_hint::kNumberOrOddball,
                    CallParameters::feedback(p),
                ),
                input,
                effect,
                control,
            ),
        );
        input = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberToUint32(Self::simplified(this)),
            input,
        );
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberClz32(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 20.2.2.24 Math.max ( value1, value2, ...values )
    /// ES6 section 20.2.2.25 Math.min ( value1, value2, ...values )
    pub unsafe fn ReduceMathMinMax(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        empty_value: *mut Node,
    ) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                empty_value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(empty_value);
        }
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        effect = TFGraph::NewNode_Operator_ptr_T_Node_ptr_Node_ptr_70::<Object>(
            Self::graph(this),
            SimplifiedOperatorBuilder::SpeculativeToNumber(
                Self::simplified(this),
                number_operation_hint::kNumberOrOddball,
                CallParameters::feedback(p),
            ),
            JSCallOrConstructNode::Argument(&raw const n.base, 0),
            effect,
            control,
        );
        let mut value = effect;
        let mut i: i32 = 1;
        while i < JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) {
            effect = TFGraph::NewNode_Operator_ptr_T_Node_ptr_Node_ptr_70::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    Self::simplified(this),
                    number_operation_hint::kNumberOrOddball,
                    CallParameters::feedback(p),
                ),
                JSCallOrConstructNode::Argument(&raw const n.base, i),
                effect,
                control,
            );
            let input = effect;
            value = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), op, value, input);
            i += 1;
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect,
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kJSConstruct => return Self::ReduceJSConstruct(this, node),
            IrOpcode::kJSConstructWithArrayLike => return Self::ReduceJSConstructWithArrayLike(this, node),
            IrOpcode::kJSConstructWithSpread => return Self::ReduceJSConstructWithSpread(this, node),
            IrOpcode::kJSConstructForwardAllArgs => return Self::ReduceJSConstructForwardAllArgs(this, node),
            IrOpcode::kJSCall => return Self::ReduceJSCall(this, node),
            IrOpcode::kJSCallWithArrayLike => return Self::ReduceJSCallWithArrayLike(this, node),
            IrOpcode::kJSCallWithSpread => return Self::ReduceJSCallWithSpread(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    /// Processes the waitlist gathered while the reducer was running,
    /// and does a final attempt to reduce the nodes in the waitlist.
    pub unsafe fn Finalize(this: *mut Self) {
        // TODO(turbofan): This is not the best solution; ideally we would be able
        // to teach the GraphReducer about arbitrary dependencies between different
        // nodes, even if they don't show up in the use list of the other node.
        rt::local!(waitlist, __Cr_set_Node_ptr_b0570);
        __Cr_set_Node_ptr_b0570::ctor_T(waitlist, &raw mut (*this).waitlist_);
        let _waitlist = rt::guard(waitlist);
        let mut begin_1 =
            __Cr_set_Node_ptr_b0570::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(waitlist);
        let end_1 =
            __Cr_set_Node_ptr_b0570::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(waitlist);
        while __Cr_op_ne_T_T_76893::<*mut Node, __Cr___tree_node_c55ed<*mut Node, *mut Node>>(begin_1, end_1) {
            let node = *__tree_const_iterator_Node_ptr_cf3d::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !Node::IsDead(node) {
                // Remember the max node id before reduction.
                let max_id = TFGraph::NodeCount(Self::graph(this)).wrapping_sub(1) as u32;
                let reduction = Self::Reduce(this, node);
                if reduction.Changed() {
                    let replacement = reduction.replacement();
                    if replacement == node {
                        AdvancedReducer::Revisit(this as *mut AdvancedReducer, node);
                    } else {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr_u32(
                            this as *mut AdvancedReducer,
                            node,
                            replacement,
                            max_id,
                        );
                    }
                }
            }
            __tree_const_iterator_Node_ptr_cf3d::op_inc(&raw mut begin_1);
        }
    }

    /// ES6 section 22.1.1 The Array Constructor
    pub unsafe fn ReduceArrayConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) == speculation_mode::kDisallowSpeculation {
            return Reducer::NoChange();
        }
        // Turn the {node} into a {JSCreateArray} call.
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let arity = CallParameters::arity_without_implicit_args(p) as usize;
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        NodeProperties::ReplaceValueInput(node, target, 0);
        NodeProperties::ReplaceValueInput(node, target, 1);
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::CreateArray(
                Self::javascript(this),
                arity,
                OptionalRef::<AllocationSiteRef>::new_nullopt_t(nullopt),
                CallParameters::feedback(JSCallNodeBase::<997>::Parameters(&raw const n)),
            ),
        );
        Reducer::Changed(node)
    }

    /// ES6 section 19.3.1.1 Boolean ( value )
    pub unsafe fn ReduceBooleanConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        // Replace the {node} with a proper {ToBoolean} operator.
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let mut value =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
            value,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-object-constructor
    pub unsafe fn ReduceObjectConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        let value = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let effect = n.base.base.effect();
        // We can fold away the Tagged<Object>(x) call if |x| is definitely not a
        // primitive.
        if NodeProperties::CanBePrimitive(Self::broker(this), value, effect) {
            if !NodeProperties::CanBeNullOrUndefined(Self::broker(this), value, effect) {
                // Turn the {node} into a {JSToObject} call if we know that
                // the {value} cannot be null or undefined.
                NodeProperties::ReplaceValueInputs(node, value);
                NodeProperties::ChangeOp(node, JSOperatorBuilder::ToObject(Self::javascript(this)));
                return Reducer::Changed(node);
            }
        } else {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    /// ES6 section 19.2.3.1 Function.prototype.apply ( thisArg, argArray )
    pub unsafe fn ReduceFunctionPrototypeApply(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let new_feedback_relation: CallFeedbackRelation =
            if CallParameters::feedback_relation(p) == call_feedback_relation::kReceiver {
                call_feedback_relation::kTarget
            } else {
                call_feedback_relation::kUnrelated
            };
        let mut arity = CallParameters::arity_without_implicit_args(p);
        if arity < 2 {
            // Degenerate cases.
            let convert_mode: ConvertReceiverMode;
            if arity == 0 {
                // Neither thisArg nor argArray was provided.
                convert_mode = convert_receiver_mode::kNullOrUndefined;
                Node::ReplaceInput(
                    node,
                    JSCallNodeBase::<997>::TargetIndex(),
                    JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr(),
                );
                Node::ReplaceInput(
                    node,
                    JSCallNodeBase::<997>::ReceiverIndex(),
                    JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
            } else {
                // The argArray was not provided, just remove the {target}.
                convert_mode = convert_receiver_mode::kAny;
                Node::RemoveInput(node, JSCallNodeBase::<997>::TargetIndex());
                arity = arity.wrapping_sub(1);
            }
            // Change {node} to a {JSCall} and try to reduce further.
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Call(
                    Self::javascript(this),
                    JSCallOrConstructNode::ArityForArgc(arity) as usize,
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    convert_mode,
                    CallParameters::speculation_mode(p),
                    new_feedback_relation,
                ),
            );
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node));
        }
        // Turn the JSCall into a JSCallWithArrayLike.
        // If {argArray} can be null or undefined, we have to generate branches since
        // JSCallWithArrayLike would throw for null or undefined.

        let target = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let this_argument = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let arguments_list = JSCallOrConstructNode::Argument(&raw const n.base, 1).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // If {arguments_list} cannot be null or undefined, we don't need
        // to expand this {node} to control-flow.
        if !NodeProperties::CanBeNullOrUndefined(Self::broker(this), arguments_list, effect) {
            // Massage the value inputs appropriately.
            Node::ReplaceInput(node, JSCallNodeBase::<997>::TargetIndex(), target);
            Node::ReplaceInput(node, JSCallNodeBase::<997>::ReceiverIndex(), this_argument);
            Node::ReplaceInput(node, JSCallOrConstructNode::ArgumentIndex(0), arguments_list);
            while {
                let v_1 = arity;
                arity = v_1.wrapping_sub(1);
                v_1
            } > 1
            {
                Node::RemoveInput(node, JSCallOrConstructNode::ArgumentIndex(1));
            }
            // Morph the {node} to a {JSCallWithArrayLike}.
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::CallWithArrayLike(
                    Self::javascript(this),
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    CallParameters::speculation_mode(p),
                    new_feedback_relation,
                ),
            );
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSCallWithArrayLike(this, node));
        }
        // Check whether {arguments_list} is null.
        let check_null = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Null>(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            arguments_list,
            JSGraph::NullConstant(Self::jsgraph(this)),
        );
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
                check_null,
                control,
            ),
        );
        let if_null =
            TFGraph::NewNode_Control(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), control);
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Control(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), control),
        );
        // Check whether {arguments_list} is undefined.
        let check_undefined = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Undefined>(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            arguments_list,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
                check_undefined,
                control,
            ),
        );
        let if_undefined =
            TFGraph::NewNode_Control(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), control);
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Control(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), control),
        );
        // Lower to {JSCallWithArrayLike} if {arguments_list} is neither null
        // nor undefined.
        let mut effect0 = effect.base.to_Node_ptr();
        let mut control0 = control.base.to_Node_ptr();
        control0 = TFGraph::NewNode_Node_ptr_d1f8(
            Self::graph(this),
            JSOperatorBuilder::CallWithArrayLike(
                Self::javascript(this),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                CallParameters::speculation_mode(p),
                new_feedback_relation,
            ),
            target,
            this_argument,
            arguments_list,
            JSCallOrConstructNode::feedback_vector(&raw const n.base),
            context,
            frame_state,
            effect0,
            control0,
        );
        effect0 = control0;
        let value0 = effect0;
        // Lower to {JSCall} if {arguments_list} is either null or undefined.
        let mut effect1 = effect.base.to_Node_ptr();
        let mut control1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_null,
            if_undefined,
        );
        control1 = TFGraph::NewNode_Operator_ptr_Node_ptr_Node_ptr_T_Node_ptr_Frame::<HeapObject>(
            Self::graph(this),
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(0) as usize,
                &CallFrequency::new(),
                &FeedbackSource::new(),
                convert_receiver_mode::kAny,
                speculation_mode::kDisallowSpeculation,
                call_feedback_relation::kUnrelated,
            ),
            target,
            this_argument,
            JSCallOrConstructNode::feedback_vector(&raw const n.base),
            context,
            frame_state,
            effect1,
            control1,
        );
        effect1 = control1;
        let value1 = effect1;
        // Rewire potential exception edges.
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut if_exception) {
            // Create appropriate {IfException} and {IfSuccess} nodes.
            let if_exception0 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                control0,
                effect0,
            );
            control0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                control0,
            );
            let if_exception1 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                control1,
                effect1,
            );
            control1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                control1,
            );
            // Join the exception edges.
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_exception0,
                if_exception1,
            );
            let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                if_exception0,
                if_exception1,
                merge,
            );
            let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                if_exception0,
                if_exception1,
                merge,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, if_exception, phi, ephi, merge);
        }
        // Join control paths.
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                control0,
                control1,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                effect0,
                effect1,
                control,
            ),
        );
        let value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            value0,
            value1,
            control,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-function.prototype.bind
    pub unsafe fn ReduceFunctionPrototypeBind(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        // Value inputs to the {node} are as follows:
        //
        //  - target, which is Function.prototype.bind JSFunction
        //  - receiver, which is the [[BoundTargetFunction]]
        //  - bound_this (optional), which is the [[BoundThis]]
        //  - and all the remaining value inputs are [[BoundArguments]]
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Ensure that the {receiver} is known to be a JSBoundFunction or
        // a JSFunction with the same [[Prototype]], and all maps we've
        // seen for the {receiver} so far indicate that {receiver} is
        // definitely a constructor or not a constructor.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let receiver_maps = MapInference::GetMaps(inference);
        let first_receiver_map = (*receiver_maps).op_index(0);
        let is_constructor = MapRef::is_constructor(&raw const first_receiver_map);
        let prototype = MapRef::prototype(&raw const first_receiver_map, Self::broker(this));
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(receiver_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(receiver_maps);
        while begin_1.op_ne(end_1) {
            let receiver_map = begin_1.op_deref();
            let map_prototype = MapRef::prototype(&raw const receiver_map, Self::broker(this));
            // Check for consistency among the {receiver_maps}.
            if !ObjectRef::equals(&raw const map_prototype.base, prototype.base)
                || MapRef::is_constructor(&raw const receiver_map) != is_constructor
                || !IsJSFunctionOrBoundFunctionOrWrappedFunction_InstanceType(MapRef::instance_type(
                    &raw const receiver_map,
                ))
            {
                return MapInference::NoChange(inference);
            }
            // Disallow binding of slow-mode functions. We need to figure out
            // whether the length and name property are in the original state.
            if MapRef::is_dictionary_map(&raw const receiver_map) {
                return MapInference::NoChange(inference);
            }
            // Check whether the length and name properties are still present
            // as AccessorInfo objects. In that case, their values can be
            // recomputed even if the actual value of the object changes.
            // This mirrors the checks done in builtins-function-gen.cc at
            // runtime otherwise.
            let minimum_nof_descriptors = JSFunctionOrBoundFunctionOrWrappedFunction::kLengthDescriptorIndex
                .max(JSFunctionOrBoundFunctionOrWrappedFunction::kNameDescriptorIndex)
                .wrapping_add(1);
            if MapRef::NumberOfOwnDescriptors(&raw const receiver_map) < minimum_nof_descriptors {
                return MapInference::NoChange(inference);
            }
            let kLengthIndex =
                InternalIndex::new(JSFunctionOrBoundFunctionOrWrappedFunction::kLengthDescriptorIndex as usize);
            let kNameIndex =
                InternalIndex::new(JSFunctionOrBoundFunctionOrWrappedFunction::kNameDescriptorIndex as usize);
            let length_string = JSHeapBroker::length_string(Self::broker(this)).base;
            let name_string = JSHeapBroker::name_string(Self::broker(this)).base;
            let length_value = MapRef::GetStrongValue(&raw const receiver_map, Self::broker(this), kLengthIndex);
            let name_value = MapRef::GetStrongValue(&raw const receiver_map, Self::broker(this), kNameIndex);
            if !length_value.to_bool() || !name_value.to_bool() {
                if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 38>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_StdoutStream_MapRef_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 35>(
                                                        op_shl_i8_array_ref::<StdoutStream, 9>(
                                                            op_shl_StdoutStream_string_0(t_1.live(), {
                                                                JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"name or length descriptors on map \0"),
                                                    ),
                                                    receiver_map,
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    3422,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return MapInference::NoChange(inference);
            }
            if !ObjectRef::equals(
                &MapRef::GetPropertyKey(&raw const receiver_map, Self::broker(this), kLengthIndex).base.base,
                length_string.base.base.base,
            ) || !ObjectRef::IsAccessorInfo(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut length_value.compiler_op_arrow_const_e4f7d(),
            )) || !ObjectRef::equals(
                &MapRef::GetPropertyKey(&raw const receiver_map, Self::broker(this), kNameIndex).base.base,
                name_string.base.base.base,
            ) || !ObjectRef::IsAccessorInfo(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut name_value.compiler_op_arrow_const_e4f7d(),
            )) {
                return MapInference::NoChange(inference);
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        // Choose the map for the resulting JSBoundFunction (but bail out in case of a
        // custom prototype).
        let map: MapRef = if is_constructor {
            NativeContextRef::bound_function_with_constructor_map(&Self::native_context(this), Self::broker(this))
        } else {
            NativeContextRef::bound_function_without_constructor_map(&Self::native_context(this), Self::broker(this))
        };
        if !ObjectRef::equals(&MapRef::prototype(&raw const map, Self::broker(this)).base, prototype.base) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Replace the {node} with a JSCreateBoundFunction.
        let arity = JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n);
        if arity > 0 {
            let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
            let mut ab = AllocationBuilder::new(
                Self::jsgraph(this),
                Self::broker(this),
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
            );
            if !AllocationBuilder::CanAllocateArray(&raw mut ab, arity, fixed_array_map, allocation_type::kYoung) {
                return Reducer::NoChange();
            }
        }
        let arity_with_bound_this = arity.max(JSCallReducer_ReduceFunctionPrototypeBind_kBoundThis);
        let input_count = arity_with_bound_this
            .wrapping_add(JSCallReducer_ReduceFunctionPrototypeBind_kReceiverContextEffectAndControl);
        let inputs = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(
            TFGraph::zone(Self::graph(this)),
            input_count as usize,
        );
        let mut cursor: i32 = 0;
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *inputs.offset(v_3 as isize) = receiver;
        *inputs.offset({
            let v_4 = cursor;
            cursor = v_4.wrapping_add(1);
            v_4
        } as isize) =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr(); // bound_this.
        for i in 1..arity {
            let v_5 = cursor;
            cursor = v_5.wrapping_add(1);
            *inputs.offset(v_5 as isize) = JSCallOrConstructNode::Argument(&raw const n.base, i).to_Node_ptr();
        }
        let v_6 = cursor;
        cursor = v_6.wrapping_add(1);
        *inputs.offset(v_6 as isize) = context;
        let v_7 = cursor;
        cursor = v_7.wrapping_add(1);
        *inputs.offset(v_7 as isize) = effect.base.to_Node_ptr();
        let v_8 = cursor;
        cursor = v_8.wrapping_add(1);
        *inputs.offset(v_8 as isize) = control.base.to_Node_ptr();
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_i32(
                Self::graph(this),
                JSOperatorBuilder::CreateBoundFunction(
                    Self::javascript(this),
                    arity_with_bound_this.wrapping_sub(JSCallReducer_ReduceFunctionPrototypeBind_kBoundThis) as usize,
                    map,
                ),
                input_count,
                inputs,
                false,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }
}

/// Replace the {node} with a JSCreateBoundFunction.
pub const JSCallReducer_ReduceFunctionPrototypeBind_kBoundThis: i32 = 1;

pub const JSCallReducer_ReduceFunctionPrototypeBind_kReceiverContextEffectAndControl: i32 = 4;

impl JSCallReducer {
    /// ES6 section 19.2.3.3 Function.prototype.call (thisArg, ...args)
    pub unsafe fn ReduceFunctionPrototypeCall(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Change context of {node} to the Function.prototype.call context,
        // to ensure any exception is thrown in the correct context.
        let m = HeapObjectMatcher::new(target);
        let context: *mut Node =
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                && ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
            {
                let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    JSFunctionRef::context(&raw const function, Self::broker(this)).base.base,
                    Self::broker(this),
                )
            } else {
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForJSFunctionContext(),
                        ),
                        target,
                        effect,
                        control,
                    ),
                )
            };
        NodeProperties::ReplaceContextInput(node, context);
        NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
        // Remove the target from {node} and use the receiver as target instead, and
        // the thisArg becomes the new target.  If thisArg was not provided, insert
        // undefined instead.
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let convert_mode: ConvertReceiverMode;
        if arity == 0 {
            // The thisArg was not provided, use undefined as receiver.
            convert_mode = convert_receiver_mode::kNullOrUndefined;
            Node::ReplaceInput(
                node,
                JSCallNodeBase::<997>::TargetIndex(),
                JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr(),
            );
            Node::ReplaceInput(
                node,
                JSCallNodeBase::<997>::ReceiverIndex(),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
        } else {
            // Just remove the target, which is the first value input.
            convert_mode = convert_receiver_mode::kAny;
            Node::RemoveInput(node, JSCallNodeBase::<997>::TargetIndex());
            arity = arity.wrapping_sub(1);
        }
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(arity) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                convert_mode,
                CallParameters::speculation_mode(p),
                call_feedback_relation::kUnrelated,
            ),
        );
        // Try to further reduce the JSCall {node}.
        Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node))
    }

    /// ES6 section 19.2.3.6 Function.prototype [ @@hasInstance ] (V)
    pub unsafe fn ReduceFunctionPrototypeHasInstance(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let object =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // TODO(turbofan): If JSOrdinaryToInstance raises an exception, the
        // stack trace doesn't contain the @@hasInstance call; we have the
        // corresponding bug in the baseline case. Some massaging of the frame
        // state would be necessary here.

        // Morph this {node} into a JSOrdinaryHasInstance node.
        Node::ReplaceInput(node, 0, receiver);
        Node::ReplaceInput(node, 1, object);
        Node::ReplaceInput(node, 2, context);
        Node::ReplaceInput(node, 3, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 5, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 6);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::OrdinaryHasInstance(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceObjectGetPrototype(this: *mut Self, node: *mut Node, object: *mut Node) -> Reduction {
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        // Try to determine the {object} map.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), object, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let object_maps = MapInference::GetMaps(inference);
        let candidate_map = (*object_maps).op_index(0);
        let candidate_prototype = MapRef::prototype(&raw const candidate_map, Self::broker(this));
        // Check if we can constant-fold the {candidate_prototype}.
        let mut i: usize = 0;
        while i < (*object_maps).size::<ObjectData>() {
            let object_map = (*object_maps).op_index(i);
            let map_prototype = MapRef::prototype(&raw const object_map, Self::broker(this));
            if IsSpecialReceiverInstanceType(MapRef::instance_type(&raw const object_map))
                || !ObjectRef::equals(&raw const map_prototype.base, candidate_prototype.base)
            {
                // We exclude special receivers, like JSProxy or API objects that
                // might require access checks here; we also don't want to deal
                // with hidden prototypes at this point.
                return MapInference::NoChange(inference);
            }
            // The above check also excludes maps for primitive values, which is
            // important because we are not applying [[ToObject]] here as expected.
            i += 1;
        }
        if !MapInference::RelyOnMapsViaStability(inference, Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        let value =
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), candidate_prototype.base, Self::broker(this));
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 19.1.2.11 Object.getPrototypeOf ( O )
    pub unsafe fn ReduceObjectGetPrototypeOf(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let object =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        Self::ReduceObjectGetPrototype(this, node, object)
    }

    /// https://tc39.es/ecma262/#sec-object.is
    pub unsafe fn ReduceObjectIs(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let lhs = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let rhs = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        let value = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::SameValue(Self::simplified(this)),
            lhs,
            rhs,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section B.2.2.1.1 get Object.prototype.__proto__
    pub unsafe fn ReduceObjectPrototypeGetProto(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        Self::ReduceObjectGetPrototype(this, node, JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr())
    }

    /// https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    pub unsafe fn ReduceObjectPrototypeHasOwnProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let call_node = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let mut receiver = JSCallNodeBase::<997>::receiver(&raw const call_node).to_Node_ptr();
        let name =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const call_node.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let mut effect = call_node.base.base.effect();
        let control = call_node.base.base.control();
        // We can optimize a call to Object.prototype.hasOwnProperty if it's being
        // used inside a fast-mode for..in, so for code like this:
        //
        //   for (name in receiver) {
        //     if (receiver.hasOwnProperty(name)) {
        //        ...
        //     }
        //   }
        //
        // If the for..in is in fast-mode, we know that the {receiver} has {name}
        // as own property, otherwise the enumeration wouldn't include it. The graph
        // constructed by the BytecodeGraphBuilder in this case looks like this:

        // receiver
        //  ^    ^
        //  |    |
        //  |    +-+
        //  |      |
        //  |   JSToObject
        //  |      ^
        //  |      |
        //  |   JSForInNext
        //  |      ^
        //  +----+ |
        //       | |
        //  JSCall[hasOwnProperty]

        // We can constant-fold the {node} to True in this case, and insert
        // a (potentially redundant) map check to guard the fact that the
        // {receiver} map didn't change since the dominating JSForInNext. This
        // map check is only necessary when TurboFan cannot prove that there
        // is no observable side effect between the {JSForInNext} and the
        // {JSCall} to Object.prototype.hasOwnProperty.
        //
        // Looking through {JSToObject(receiver)} is only valid when {receiver} is a
        // JSReceiver; for primitives, {JSToObject} allocates a distinct wrapper.
        if Node::opcode(name) == IrOpcode::kJSForInNext {
            let n = JSForInNextNode::new(name);
            if ForInParameters::mode(n.Parameters()) != for_in_mode::kGeneric {
                let mut object = n.receiver().to_Node_ptr();
                let cache_type = n.cache_type().to_Node_ptr();
                let mut check_receiver = false;
                if Node::opcode(object) == IrOpcode::kJSToObject && NodeProperties::GetValueInput(object, 0) == receiver
                {
                    if !NodeProperties::CanBePrimitive(Self::broker(this), receiver, effect) {
                        object = receiver;
                    } else if ToObjectModeOf(Node::op(object)) == to_object_mode::kForInOrWith {
                        object = receiver;
                        check_receiver = true;
                    }
                }
                if object == receiver {
                    if check_receiver {
                        receiver = Effect::op_assign(
                            &raw mut effect,
                            TFGraph::NewNode_Node_ptr_Effect_Control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckReceiver(Self::simplified(this)),
                                receiver,
                                effect,
                                control,
                            ),
                        );
                    }
                    // No need to repeat the map check if we can prove that there's no
                    // observable side effect between {effect} and {name].
                    if !NodeProperties::NoObservableSideEffectBetween(effect.base.to_Node_ptr(), name) {
                        let receiver_map = Effect::op_assign(
                            &raw mut effect,
                            TFGraph::NewNode_Node_ptr_Effect_Control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::LoadField(
                                    Self::simplified(this),
                                    &AccessBuilder::ForMap(
                                        kMapWriteBarrier,
                                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                                    ),
                                ),
                                receiver,
                                effect,
                                control,
                            ),
                        );
                        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                            receiver_map,
                            cache_type,
                        );
                        Effect::op_assign(
                            &raw mut effect,
                            TFGraph::NewNode_Node_ptr_Effect_Control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckIf(
                                    Self::simplified(this),
                                    deoptimize_reason::kWrongMap,
                                    &FeedbackSource::new(),
                                ),
                                check,
                                effect,
                                control,
                            ),
                        );
                    }
                    let value = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        effect.base.to_Node_ptr(),
                        control.base.to_Node_ptr(),
                    );
                    return AdvancedReducer::Replace(value);
                }
                // We can also optimize for this case below:

                // receiver(is a heap constant with fast map)
                //  ^
                //  |    object(all keys are enumerable)
                //  |      ^
                //  |      |
                //  |   JSForInNext
                //  |      ^
                //  +----+ |
                //       | |
                //  JSCall[hasOwnProperty]

                // We can replace the {JSCall} with several internalized string
                // comparisons.

                if Node::opcode(receiver) == IrOpcode::kHeapConstant {
                    rt::local!(inference, MapInference);
                    MapInference::ctor(inference, Self::broker(this), receiver, effect);
                    let _inference = rt::guard(inference);
                    if !MapInference::HaveMaps(inference) {
                        return MapInference::NoChange(inference);
                    }
                    let receiver_maps = MapInference::GetMaps(inference);
                    if (*receiver_maps).size::<ObjectData>() == 1 {
                        let receiver_map = ZoneCompactSet::<MapRef>::begin(receiver_maps).op_deref();
                        let instance_type = MapRef::instance_type(&raw const receiver_map);
                        let nof = MapRef::NumberOfOwnDescriptors(&raw const receiver_map);
                        // We set a heuristic value to limit the compare instructions number.
                        if nof > 4
                            || instance_type <= instance_types::LAST_SPECIAL_RECEIVER_TYPE
                            || MapRef::is_dictionary_map(&raw const receiver_map)
                        {
                            return MapInference::NoChange(inference);
                        }
                        // Replace builtin call with several internalized string comparisons.
                        let p = JSCallNodeBase::<997>::Parameters(&raw const call_node);
                        MapInference::RelyOnMapsPreferStability(
                            inference,
                            Self::dependencies(this),
                            Self::jsgraph(this),
                            &raw mut effect,
                            control,
                            CallParameters::feedback(p),
                        );
                        rt::local!(gasm, JSGraphAssembler);
                        JSGraphAssembler::ctor(
                            gasm,
                            Self::broker(this),
                            Self::jsgraph(this),
                            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                            branch_semantics::kJS,
                            &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
                            false,
                        );
                        let _gasm = rt::guard(gasm);
                        GraphAssembler::InitializeEffectControl(
                            gasm as *mut GraphAssembler,
                            effect.base.to_Node_ptr(),
                            control.base.to_Node_ptr(),
                        );
                        let mut done = rt::room!(GraphAssemblerLabel_1);
                        GraphAssembler::MakeLabel_MachineRepresentation(
                            &raw mut done,
                            gasm as *mut GraphAssembler,
                            machine_representation::kTagged,
                        );
                        let descriptor_array =
                            MapRef::instance_descriptors(&raw const receiver_map, Self::broker(this));
                        let mut range_1 = InternalIndex_Range::new(nof as usize);
                        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                        let end_1 = InternalIndex_Range::end(&raw mut range_1);
                        while begin_1.op_ne(end_1) {
                            let key_index = InternalIndex::op_deref(&raw mut begin_1);
                            let receiver_key = DescriptorArrayRef::GetPropertyKey(
                                &raw const descriptor_array,
                                Self::broker(this),
                                key_index,
                            );
                            let lhs = JSGraph::HeapConstantNoHole(
                                Self::jsgraph(this),
                                Handle::<HeapObject>::new_T_172::<Name>(NameRef::object(&raw const receiver_key)),
                            );
                            GraphAssembler::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920::<Boolean>(
                                gasm as *mut GraphAssembler,
                                JSGraphAssembler::ReferenceEqual(
                                    gasm,
                                    TNode::<Object>::UncheckedCast(lhs),
                                    TNode::<Object>::UncheckedCast(name),
                                )
                                .to_Node_ptr(),
                                &raw mut done,
                                JSGraphAssembler::TrueConstant(gasm),
                            );
                            InternalIndex::op_inc(&raw mut begin_1);
                        }
                        GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<Boolean>(
                            gasm as *mut GraphAssembler,
                            &raw mut done,
                            JSGraphAssembler::FalseConstant(gasm),
                        );
                        GraphAssembler::Bind::<1>(gasm as *mut GraphAssembler, &raw mut done);
                        let value = GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0);
                        AdvancedReducer::ReplaceWithValue(
                            this as *mut AdvancedReducer,
                            node,
                            value,
                            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
                            GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
                        );
                        return AdvancedReducer::Replace(value);
                    }
                    return MapInference::NoChange(inference);
                }
            }
        }
        Reducer::NoChange()
    }

    /// https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    pub unsafe fn ReduceObjectPrototypeIsPrototypeOf(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let value = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let effect = n.base.base.effect();
        // Ensure that the {receiver} is known to be a JSReceiver (so that
        // the ToObject step of Object.prototype.isPrototypeOf is a no-op).
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAreJSReceiver(inference) {
            return Reducer::NoChange();
        }
        // We don't check whether {value} is a proper JSReceiver here explicitly,
        // and don't explicitly rule out Primitive {value}s, since all of them
        // have null as their prototype, so the prototype chain walk inside the
        // JSHasInPrototypeChain operator immediately aborts and yields false.
        NodeProperties::ReplaceValueInput(node, value, JSCallNodeBase::<997>::TargetIndex());
        let mut i = Operator::ValueInputCount(Node::op(node));
        while i > 2 {
            Node::RemoveInput(node, 2);
            i -= 1;
        }
        NodeProperties::ChangeOp(node, JSOperatorBuilder::HasInPrototypeChain(Self::javascript(this)));
        Reducer::Changed(node)
    }

    /// ES6 section 26.1.1 Reflect.apply ( target, thisArgument, argumentsList )
    pub unsafe fn ReduceReflectApply(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let mut arity = CallParameters::arity_without_implicit_args(p);
        // Massage value inputs appropriately.
        Node::RemoveInput(node, JSCallNodeBase::<997>::ReceiverIndex());
        Node::RemoveInput(node, JSCallNodeBase::<997>::TargetIndex());
        while arity < 3 {
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                arity,
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            arity += 1;
        }
        while {
            let v_1 = arity;
            arity = v_1.wrapping_sub(1);
            v_1
        } > 3
        {
            Node::RemoveInput(node, arity);
        }
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::CallWithArrayLike(
                Self::javascript(this),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                CallParameters::speculation_mode(p),
                call_feedback_relation::kUnrelated,
            ),
        );
        Reducer::Changed(node).FollowedBy(Self::ReduceJSCallWithArrayLike(this, node))
    }

    /// ES6 section 26.1.2 Reflect.construct ( target, argumentsList [, newTarget] )
    pub unsafe fn ReduceReflectConstruct(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let mut arity = CallParameters::arity_without_implicit_args(p);
        // Massage value inputs appropriately.
        let arg_target = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this));
        let arg_argument_list = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this));
        let arg_new_target = JSCallOrConstructNode::ArgumentOr(&raw const n.base, 2, arg_target);
        Node::RemoveInput(node, JSCallNodeBase::<997>::ReceiverIndex());
        Node::RemoveInput(node, JSCallNodeBase::<997>::TargetIndex());
        // TODO(jgruber): This pattern essentially ensures that we have the correct
        // number of inputs for a given argument count. Wrap it in a helper function.
        while arity < 3 {
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                arity,
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            arity += 1;
        }
        while {
            let v_1 = arity;
            arity = v_1.wrapping_sub(1);
            v_1
        } > 3
        {
            Node::RemoveInput(node, arity);
        }
        Node::ReplaceInput(node, JSConstructNodeBase::<1004>::TargetIndex(), arg_target.to_Node_ptr());
        Node::ReplaceInput(node, JSConstructNodeBase::<1004>::NewTargetIndex(), arg_new_target.to_Node_ptr());
        Node::ReplaceInput(node, JSCallOrConstructNode::ArgumentIndex(0), arg_argument_list.to_Node_ptr());
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::ConstructWithArrayLike(
                Self::javascript(this),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
            ),
        );
        Reducer::Changed(node).FollowedBy(Self::ReduceJSConstructWithArrayLike(this, node))
    }

    /// ES6 section 26.1.7 Reflect.getPrototypeOf ( target )
    pub unsafe fn ReduceReflectGetPrototypeOf(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let target =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        Self::ReduceObjectGetPrototype(this, node, target)
    }

    /// ES6 section https://tc39.es/ecma262/#sec-object.create Object.create(proto,
    /// properties)
    pub unsafe fn ReduceObjectCreate(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let properties =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        if properties != JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr() {
            return Reducer::NoChange();
        }
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let prototype =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        Node::ReplaceInput(node, 0, prototype);
        Node::ReplaceInput(node, 1, context);
        Node::ReplaceInput(node, 2, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 3, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 5);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::CreateObject(Self::javascript(this)));
        Reducer::Changed(node)
    }

    /// https://tc39.es/ecma262/#sec-reflect.get
    pub unsafe fn ReduceReflectGet(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let arity = CallParameters::arity_without_implicit_args(p);
        if arity != 2 && arity != 3 {
            return Reducer::NoChange();
        }
        let target = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let key = JSCallOrConstructNode::Argument(&raw const n.base, 1).to_Node_ptr();
        let mut receiver: *mut Node = std::ptr::null_mut::<Node>();
        if arity == 3 {
            receiver = JSCallOrConstructNode::Argument(&raw const n.base, 2).to_Node_ptr();
        }
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Check whether {target} is a JSReceiver.
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
            target,
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check,
            control,
        );
        // Throw an appropriate TypeError if the {target} is not a JSReceiver.
        let mut if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_Node_ptr();
        efalse = TFGraph::NewNode_Node_ptr_c7fb(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime_usize(
                Self::javascript(this),
                Runtime::kThrowTypeError,
                2,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            ),
            JSGraph::ConstantNoHole(Self::jsgraph(this), message_template::kCalledOnNonObject as f64),
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_ReflectGet_string_49451(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            ),
            context,
            frame_state,
            efalse,
            if_false,
        );
        if_false = efalse;
        // Otherwise just use the existing GetPropertyStub or GetPropertyWithReceiver.
        let mut if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_Node_ptr();
        let vtrue: *mut Node = if arity == 3 {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::GetPropertyWithReceiver);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            );
            let stub_code = JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
            );
            let on_non_existent = JSGraph::SmiConstant(Self::jsgraph(this), 1); // kReturnUndefined
            if_true = TFGraph::NewNode_Node_ptr_37f9(
                Self::graph(this),
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                stub_code,
                target,
                key,
                receiver,
                on_non_existent,
                context,
                frame_state,
                etrue,
                if_true,
            );
            etrue = if_true;
            etrue
        } else {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::GetProperty);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            );
            let stub_code = JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
            );
            if_true = TFGraph::NewNode_Node_ptr_866d(
                Self::graph(this),
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                stub_code,
                target,
                key,
                context,
                frame_state,
                etrue,
                if_true,
            );
            etrue = if_true;
            etrue
        };
        // Rewire potential exception edges.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            // Create appropriate {IfException} and {IfSuccess} nodes.
            let extrue = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                etrue,
                if_true,
            );
            if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                if_true,
            );
            let exfalse = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                efalse,
                if_false,
            );
            if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                if_false,
            );
            // Join the exception edges.
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                extrue,
                exfalse,
            );
            let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                extrue,
                exfalse,
                merge,
            );
            let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                extrue,
                exfalse,
                merge,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
        }
        // Connect the throwing path to end.
        if_false = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Throw(Self::common(this)),
            efalse,
            if_false,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            if_false,
        );
        // Continue on the regular path.
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, vtrue, etrue, if_true);
        Reducer::Changed(vtrue)
    }

    /// https://tc39.es/ecma262/#sec-reflect.has
    pub unsafe fn ReduceReflectHas(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let target =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let key = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        // Check whether {target} is a JSReceiver.
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
            target,
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check,
            control,
        );
        // Throw an appropriate TypeError if the {target} is not a JSReceiver.
        let mut if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_Node_ptr();
        efalse = TFGraph::NewNode_Node_ptr_c7fb(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime_usize(
                Self::javascript(this),
                Runtime::kThrowTypeError,
                2,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            ),
            JSGraph::ConstantNoHole(Self::jsgraph(this), message_template::kCalledOnNonObject as f64),
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_ReflectHas_string_099cb(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            ),
            context,
            frame_state,
            efalse,
            if_false,
        );
        if_false = efalse;
        // Otherwise just use the existing {JSHasProperty} logic.
        let mut if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_Node_ptr();
        // TODO(magardn): collect feedback so this can be optimized
        if_true = TFGraph::NewNode_Operator_ptr_Node_ptr_Node_ptr_T_Node_ptr_Frame::<Undefined>(
            Self::graph(this),
            JSOperatorBuilder::HasProperty(Self::javascript(this), &FeedbackSource::new()),
            target,
            key,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
            context,
            frame_state,
            etrue,
            if_true,
        );
        etrue = if_true;
        let vtrue = etrue;
        // Rewire potential exception edges.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            // Create appropriate {IfException} and {IfSuccess} nodes.
            let extrue = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                etrue,
                if_true,
            );
            if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                if_true,
            );
            let exfalse = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                efalse,
                if_false,
            );
            if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                if_false,
            );
            // Join the exception edges.
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                extrue,
                exfalse,
            );
            let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                extrue,
                exfalse,
                merge,
            );
            let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                extrue,
                exfalse,
                merge,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
        }
        // Connect the throwing path to end.
        if_false = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Throw(Self::common(this)),
            efalse,
            if_false,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            if_false,
        );
        // Continue on the regular path.
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, vtrue, etrue, if_true);
        Reducer::Changed(vtrue)
    }
}

pub unsafe fn CanInlineArrayIteratingBuiltin(
    broker: *mut JSHeapBroker,
    receiver_maps: *const ZoneCompactSet<MapRef>,
    kind_return: *mut ElementsKind,
) -> bool {
    *kind_return = MapRef::elements_kind(&(*receiver_maps).op_index(0));
    let mut begin_1 = ZoneCompactSet::<MapRef>::begin(receiver_maps);
    let end_1 = ZoneCompactSet::<MapRef>::end(receiver_maps);
    while begin_1.op_ne(end_1) {
        let map = begin_1.op_deref();
        if !MapRef::supports_fast_array_iteration(&raw const map, broker)
            || !UnionElementsKindUptoSize(kind_return, MapRef::elements_kind(&raw const map))
        {
            return false;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn CanInlineArrayResizingBuiltin(
    broker: *mut JSHeapBroker,
    receiver_maps: *const ZoneCompactSet<MapRef>,
    kinds: *mut vector_JsType,
    builtin_is_push: bool,
) -> bool {
    let mut begin_1 = ZoneCompactSet::<MapRef>::begin(receiver_maps);
    let end_1 = ZoneCompactSet::<MapRef>::end(receiver_maps);
    while begin_1.op_ne(end_1) {
        let map = begin_1.op_deref();
        if !MapRef::supports_fast_array_resize(&raw const map, broker) {
            return false;
        }
        // TODO(turbofan): We should also handle fast holey double elements once
        // we got the hole NaN mess sorted out in TurboFan/V8.
        if MapRef::elements_kind(&raw const map) == HOLEY_DOUBLE_ELEMENTS && !builtin_is_push {
            return false;
        }
        let current_kind = MapRef::elements_kind(&raw const map);
        let mut kind_ptr = vector_JsType::data(kinds);
        let mut i: usize = 0;
        while i < vector_JsType::size(kinds) {
            if UnionElementsKindUptoPackedness(kind_ptr, current_kind) {
                break;
            }
            i += 1;
            kind_ptr = kind_ptr.add(1);
        }
        if i == vector_JsType::size(kinds) {
            vector_JsType::__Cr_push_back_T_6a5d9(kinds, current_kind);
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    true
}

/// Wraps common setup code for iterating array builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinHelper {
    pub can_reduce_: bool,
    pub has_stability_dependency_: bool,
    pub all_elements_kinds_equal_: bool,
    pub receiver_: *mut Node,
    pub effect_: Effect,
    pub control_: Control,
    pub inference_: MapInference,
    pub elements_kind_: ElementsKind,
}

impl rt::Destroy for IteratingArrayBuiltinHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratingArrayBuiltinHelper) { IteratingArrayBuiltinHelper::dtor(this) }
}

impl IteratingArrayBuiltinHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MapInference::dtor(&raw mut (*this).inference_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        node: *mut Node,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        dependencies: *mut CompilationDependencies,
    ) {
        (*this).can_reduce_ = false;
        (*this).has_stability_dependency_ = false;
        (*this).all_elements_kinds_equal_ = false;
        (*this).receiver_ = NodeProperties::GetValueInput(node, 1);
        (*this).effect_ = Effect::new(NodeProperties::GetEffectInput(node, 0));
        (*this).control_ = Control::new(NodeProperties::GetControlInput(node, 0));
        MapInference::ctor(&raw mut (*this).inference_, broker, (*this).receiver_, (*this).effect_);
        if !(*v8_flags.p()).turbo_inline_array_builtins.to_bool() {
            return;
        }
        let p = CallParametersOf(Node::op(node));
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return;
        }
        // Try to determine the {receiver} map.
        if !MapInference::HaveMaps(&raw const (*this).inference_) {
            return;
        }
        let receiver_maps = MapInference::GetMaps(&raw mut (*this).inference_);
        if !CanInlineArrayIteratingBuiltin(broker, receiver_maps, &raw mut (*this).elements_kind_) {
            return;
        }
        (*this).all_elements_kinds_equal_ =
            __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_b8c58(
                ZoneCompactSet::<MapRef>::begin(receiver_maps),
                ZoneCompactSet::<MapRef>::end(receiver_maps),
                IteratingArrayBuiltinHelper_ctor_Lambda { this_: this },
            );
        // TODO(jgruber): May only be needed for holey elements kinds.
        if !CompilationDependencies::DependOnNoElementsProtector(dependencies) {
            return;
        }
        (*this).has_stability_dependency_ = MapInference::RelyOnMapsPreferStability(
            &raw mut (*this).inference_,
            dependencies,
            jsgraph,
            &raw mut (*this).effect_,
            (*this).control_,
            CallParameters::feedback(p),
        );
        (*this).can_reduce_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinHelper_ctor_Lambda {
    pub this_: *mut IteratingArrayBuiltinHelper,
}

impl IteratingArrayBuiltinHelper_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        MapRef::elements_kind(&raw const map) == (*(*this).this_).elements_kind_
    }
}

impl IteratingArrayBuiltinHelper {
    #[inline]
    pub unsafe fn can_reduce(this: *const Self) -> bool { (*this).can_reduce_ }

    #[inline]
    pub unsafe fn has_stability_dependency(this: *const Self) -> bool { (*this).has_stability_dependency_ }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> Effect { (*this).effect_ }

    #[inline]
    pub unsafe fn control(this: *const Self) -> Control { (*this).control_ }

    #[inline]
    pub unsafe fn inference(this: *mut Self) -> *mut MapInference { &raw mut (*this).inference_ }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { (*this).elements_kind_ }

    /// False when elements_kind() is a union over differing receiver kinds.
    #[inline]
    pub unsafe fn all_elements_kinds_equal(this: *const Self) -> bool { (*this).all_elements_kinds_equal_ }
}

impl JSCallReducer {
    pub unsafe fn ReduceArrayForEach(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeForEach(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArraySort(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        // Suppress for correctness fuzzing (different behavior vs. builtin).
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        // Only reduce when comparefn is statically known to be callable.
        let m = HeapObjectMatcher::new(JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr());
        let comparefn_is_callable =
            (ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                && MapRef::is_callable(&HeapObjectRef::map(
                    &HeapObjectMatcher::Ref(&raw const m, Self::broker(this)),
                    Self::broker(this),
                )))
                || m.base.base.IsJSCreateClosure()
                || m.base.base.IsCheckClosure();
        if !comparefn_is_callable {
            return Reducer::NoChange();
        }
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        // The union kind is only an upper bound on each receiver's own kind. Loads
        // through it widen and are sound; stores narrow and are not. Unlike the
        // iterating builtins, sort writes its snapshot back into the receiver.
        if !IteratingArrayBuiltinHelper::all_elements_kinds_equal(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        // Only non-holey, non-double PACKED kinds are supported.  Holey arrays need
        // hole handling; double arrays need a FixedDoubleArray temp copy.
        if IsHoleyElementsKind(IteratingArrayBuiltinHelper::elements_kind(h)) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        if IsDoubleElementsKind(IteratingArrayBuiltinHelper::elements_kind(h)) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeSort(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayReduce(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeReduce(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            array_reduce_direction::kLeft,
            shared,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayReduceRight(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeReduce(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            array_reduce_direction::kRight,
            shared,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayMap(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        // Calls CreateArray and thus requires this additional protector dependency.
        if !CompilationDependencies::DependOnArraySpeciesProtector(Self::dependencies(this)) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        let array_ctor = MapRef::GetConstructor(
            &NativeContextRef::GetInitialJSArrayMap(
                &Self::native_context(this),
                Self::broker(this),
                IteratingArrayBuiltinHelper::elements_kind(h),
            ),
            Self::broker(this),
        );
        if !array_ctor.has_value() {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph =
            TNode::<Object>::new_T::<JSArray>(IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeMap(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
                array_ctor.compiler_value_const_89a8a(),
            ));
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayFilter(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        // Calls CreateArray and thus requires this additional protector dependency.
        if !CompilationDependencies::DependOnArraySpeciesProtector(Self::dependencies(this)) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph =
            TNode::<Object>::new_T::<JSArray>(IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeFilter(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
            ));
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayFind(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeFind(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
            Self::native_context(this),
            array_find_variant::kFind,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayFindIndex(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeFind(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
            Self::native_context(this),
            array_find_variant::kFindIndex,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArrayEvery(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph =
            TNode::<Object>::new_T::<Boolean>(IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeEverySome(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
                array_every_some_variant::kEvery,
            ));
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    /// ES7 Array.prototype.inludes(searchElement[, fromIndex])
    /// https://tc39.es/ecma262/#sec-array.prototype.includes
    pub unsafe fn ReduceArrayIncludes(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeIndexOfIncludes(
            a,
            IteratingArrayBuiltinHelper::elements_kind(h),
            array_index_of_includes_variant::kIncludes,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    /// ES6 Array.prototype.indexOf(searchElement[, fromIndex])
    /// https://tc39.es/ecma262/#sec-array.prototype.indexof
    pub unsafe fn ReduceArrayIndexOf(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeIndexOfIncludes(
            a,
            IteratingArrayBuiltinHelper::elements_kind(h),
            array_index_of_includes_variant::kIndexOf,
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceArraySome(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::local!(h, IteratingArrayBuiltinHelper);
        IteratingArrayBuiltinHelper::ctor(h, node, Self::broker(this), Self::jsgraph(this), Self::dependencies(this));
        let _h = rt::guard(h);
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::NoChange(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_Node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_Node_ptr(),
        );
        let subgraph =
            TNode::<Object>::new_T::<Boolean>(IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeEverySome(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
                array_every_some_variant::kSome,
            ));
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    pub unsafe fn ReduceWasmMethodWrapper(
        this: *mut Self,
        node: *mut Node,
        function: JSFunctionRef,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        if !SharedFunctionInfoRef::HasBuiltinId(&raw const shared)
            || SharedFunctionInfoRef::builtin_id(&raw const shared) != builtin::WasmMethodWrapper
        {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if (*CallParameters::feedback(p)).IsValid()
            && CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation
        {
            return Reducer::NoChange();
        }
        // Duplicate the receiver into the first argument slot...
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            JSCallOrConstructNode::FirstArgumentIndex(),
            JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr(),
        );
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(
                    JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n).wrapping_add(1),
                ) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                convert_receiver_mode::kAny,
                CallParameters::speculation_mode(p),
                call_feedback_relation::kUnrelated,
            ),
        );
        // ...and call the target function directly.
        let context = JSFunctionRef::context(&raw const function, Self::broker(this));
        let target = ContextRef::get(&raw const context, Self::broker(this), kMethodWrapperContextSlot);
        if !target.has_value() {
            // This is unexpected; if you see this happening please tell
            // jkummerow@chromium.org how to reproduce it.
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 38>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_ContextRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 26>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"target value for context \0"),
                                                ),
                                                context,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                4364,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Reducer::NoChange();
        }
        Node::ReplaceInput(
            node,
            JSCallNodeBase::<997>::TargetIndex(),
            JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                target.compiler_value_const_89a8a(),
                Self::broker(this),
            ),
        );
        Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node))
    }
}

pub unsafe fn CanInlineJSToWasmCall(wasm_signature: *const CanonicalSig) -> bool {
    if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) > 1 {
        return false;
    }
    let range_1 = Signature::<CanonicalValueType>::all(wasm_signature as *const Signature<CanonicalValueType>);
    for type_ in rt::values(range_1.begin(), range_1.end()) {
        if !kWasmI32.op_eq_CanonicalValueType(type_)
            && !kWasmI64.op_eq_CanonicalValueType(type_)
            && !kWasmF32.op_eq_CanonicalValueType(type_)
            && !kWasmF64.op_eq_CanonicalValueType(type_)
            && !kWasmExternRef.base.op_eq_CanonicalValueType(type_)
        {
            return false;
        }
    }
    true
}

impl JSCallReducer {
    pub unsafe fn ReduceCallWasmFunction(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
        function_data: internal_Tagged_c3d49<WasmExportedFunctionData>,
    ) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        // Avoid deoptimization loops if feedback says we should be conservative.
        if (*CallParameters::feedback(p)).IsValid()
            && CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation
        {
            return Reducer::NoChange();
        }
        if WasmExportedFunctionData::is_promising(function_data.op_arrow()) {
            return Reducer::NoChange();
        }
        let instance_data = WasmExportedFunctionData::instance_data(function_data.op_arrow());
        let wasm_signature = WasmInternalFunction::sig(
            WasmFunctionData::internal(function_data.op_arrow() as *const WasmFunctionData).op_arrow(),
        );
        if !CanInlineJSToWasmCall(wasm_signature) {
            return Reducer::NoChange();
        }
        let native_module = WasmTrustedInstanceData::native_module(instance_data.op_arrow());
        let wasm_function_index = WasmExportedFunctionData::function_index(function_data.op_arrow());
        if (*this).wasm_native_module_for_inlining_.is_null() {
            (*this).wasm_native_module_for_inlining_ = native_module;
        }
        // Keep the instance data (and thus the NativeModule) alive via a GC root.
        JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<WasmTrustedInstanceData>(
            Self::broker(this),
            instance_data,
        );
        let internal_function = JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<WasmInternalFunction>(
            Self::broker(this),
            WasmFunctionData::internal(function_data.op_arrow() as *const WasmFunctionData),
        );
        // TODO(mliedtke): We should be able to remove module, signature, native
        // module and function index from the SharedFunctionInfoRef. However, for some
        // reason I may dereference the SharedFunctionInfoRef here but not in
        // JSInliningHeuristic later on.
        let op = JSOperatorBuilder::CallWasm(
            Self::javascript(this),
            native_module,
            wasm_function_index,
            shared,
            CallParameters::feedback(p),
            internal_function,
        );
        let mut actual_arity = JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) as usize;
        let expected_arity =
            Signature::<CanonicalValueType>::parameter_count(wasm_signature as *const Signature<CanonicalValueType>);
        // Remove additional inputs.
        while actual_arity > expected_arity {
            let removal_index = JSCallOrConstructNode::FirstArgumentIndex().wrapping_add(expected_arity as i32);
            Node::RemoveInput(node, removal_index);
            actual_arity -= 1;
        }
        // Add missing inputs.
        while actual_arity < expected_arity {
            let insertion_index = JSCallOrConstructNode::ArgumentIndex(
                JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n),
            );
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                insertion_index,
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            actual_arity += 1;
        }
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceCallApiFunction(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let argc = CallParameters::arity_without_implicit_args(p);
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let global_proxy = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::global_proxy_object(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        let mut receiver: *mut Node = if CallParameters::convert_mode(p) == convert_receiver_mode::kNullOrUndefined {
            global_proxy
        } else {
            JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr()
        };
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        if !SharedFunctionInfoRef::function_template_info(&raw const shared, Self::broker(this)).has_value() {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 38>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_f868(
                                                op_shl_i8_array_ref::<StdoutStream, 44>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"FunctionTemplateInfo for function with SFI \0"),
                                                ),
                                                shared,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                4481,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Reducer::NoChange();
        }
        // See if we can optimize this API call to {shared}.
        let mut function_template_info =
            SharedFunctionInfoRef::function_template_info(&raw const shared, Self::broker(this))
                .compiler_value_const_3c399();
        if FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info)
            && FunctionTemplateInfoRef::is_signature_undefined(&raw const function_template_info, Self::broker(this))
        {
            // We might be able to
            // optimize the API call depending on the {function_template_info}.
            // If the API function accepts any kind of {receiver}, we only need to
            // ensure that the {receiver} is actually a JSReceiver at this point,
            // and also pass that as the {holder}. There are two independent bits
            // here:
            //
            //  a. When the "accept any receiver" bit is set, it means we don't
            //     need to perform access checks, even if the {receiver}'s map
            //     has the "needs access check" bit set.
            //  b. When the {function_template_info} has no signature, we don't
            //     need to do the compatible receiver check, since all receivers
            //     are considered compatible at that point, and the {receiver}
            //     will be pass as the {holder}.
            //
            receiver = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_8bc6(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ConvertReceiver(Self::simplified(this), CallParameters::convert_mode(p)),
                    receiver,
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        Self::native_context(this).base.base.base,
                        Self::broker(this),
                    ),
                    global_proxy,
                    effect,
                    control,
                ),
            );
        } else {
            // Try to infer the {receiver} maps from the graph.
            rt::local!(inference, MapInference);
            MapInference::ctor(inference, Self::broker(this), receiver, effect);
            let _inference = rt::guard(inference);
            if MapInference::HaveMaps(inference) {
                let receiver_maps = MapInference::GetMaps(inference);
                let first_receiver_map = (*receiver_maps).op_index(0);
                // See if we can constant-fold the compatible receiver checks.
                let api_holder = FunctionTemplateInfoRef::LookupHolderOfExpectedType(
                    &raw mut function_template_info,
                    Self::broker(this),
                    first_receiver_map,
                );
                if api_holder.lookup == CallOptimization::kHolderNotFound {
                    return MapInference::NoChange(inference);
                }
                // Check that all {receiver_maps} are actually JSReceiver maps and
                // that the {function_template_info} accepts them without access
                // checks (even if "access check needed" is set for {receiver}).
                //
                // Note that we don't need to know the concrete {receiver} maps here,
                // meaning it's fine if the {receiver_maps} are unreliable, and we also
                // don't need to install any stability dependencies, since the only
                // relevant information regarding the {receiver} is the Map::constructor
                // field on the root map (which is different from the JavaScript exposed
                // "constructor" property) and that field cannot change.
                //
                // So if we know that {receiver} had a certain constructor at some point
                // in the past (i.e. it had a certain map), then this constructor is going
                // to be the same later, since this information cannot change with map
                // transitions.
                //
                // The same is true for the instance type, e.g. we still know that the
                // instance type is JSObject even if that information is unreliable, and
                // the "access check needed" bit, which also cannot change later.
                rt::check!(
                    MapRef::IsJSReceiverMap(&raw const first_receiver_map),
                    V8_Fatal,
                    c"first_receiver_map.IsJSReceiverMap()"
                );
                rt::check!(
                    !MapRef::is_access_check_needed(&raw const first_receiver_map)
                        || FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info),
                    V8_Fatal,
                    c"!first_receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver()"
                );
                let mut i: usize = 1;
                while i < (*receiver_maps).size::<ObjectData>() {
                    let receiver_map = (*receiver_maps).op_index(i);
                    let holder_i = FunctionTemplateInfoRef::LookupHolderOfExpectedType(
                        &raw mut function_template_info,
                        Self::broker(this),
                        receiver_map,
                    );
                    if api_holder.lookup != holder_i.lookup {
                        return MapInference::NoChange(inference);
                    }
                    if holder_i.lookup == CallOptimization::kHolderFound {
                        if !ObjectRef::equals(
                            OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(
                                &mut api_holder.holder.compiler_op_arrow_const_649d4(),
                            ) as *const ObjectRef,
                            holder_i.holder.compiler_op_deref_const_42eec().base.base.base,
                        ) {
                            return MapInference::NoChange(inference);
                        }
                    }
                    rt::check!(
                        MapRef::IsJSReceiverMap(&raw const receiver_map),
                        V8_Fatal,
                        c"receiver_map.IsJSReceiverMap()"
                    );
                    rt::check!(
                        !MapRef::is_access_check_needed(&raw const receiver_map)
                            || FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info),
                        V8_Fatal,
                        c"!receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver()"
                    );
                    i += 1;
                }
                if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation
                    && !MapInference::RelyOnMapsViaStability(inference, Self::dependencies(this))
                {
                    // We were not able to make the receiver maps reliable without map
                    // checks but doing map checks would lead to deopt loops, so give up.
                    return MapInference::NoChange(inference);
                }
                // TODO(neis): The maps were used in a way that does not actually require
                // map checks or stability dependencies.
                MapInference::RelyOnMapsPreferStability(
                    inference,
                    Self::dependencies(this),
                    Self::jsgraph(this),
                    &raw mut effect,
                    control,
                    CallParameters::feedback(p),
                );
            } else {
                // We don't have enough information to eliminate the access check
                // and/or the compatible receiver check, so use the generic builtin
                // that does those checks dynamically. This is still significantly
                // faster than the generic call sequence.
                let builtin_name: Builtin =
                    if FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info) {
                        builtin::CallFunctionTemplate_CheckCompatibleReceiver
                    } else if FunctionTemplateInfoRef::is_signature_undefined(
                        &raw const function_template_info,
                        Self::broker(this),
                    ) {
                        builtin::CallFunctionTemplate_CheckAccess
                    } else {
                        builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver
                    };
                // The CallFunctionTemplate builtin requires the {receiver} to be
                // an actual JSReceiver, so make sure we do the proper conversion
                // first if necessary.
                receiver = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_8bc6(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ConvertReceiver(
                            Self::simplified(this),
                            CallParameters::convert_mode(p),
                        ),
                        receiver,
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            Self::native_context(this).base.base.base,
                            Self::broker(this),
                        ),
                        global_proxy,
                        effect,
                        control,
                    ),
                );
                let callable = Builtins::CallableFor(Self::isolate(this), builtin_name);
                // implicit receiver
                let call_descriptor = Linkage::GetStubCallDescriptor(
                    TFGraph::zone(Self::graph(this)),
                    &callable.descriptor(),
                    argc.wrapping_add(1),
                    <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                    stub_call_mode::kCallCodeObject,
                );
                Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    0,
                    JSGraph::HeapConstantNoHole(
                        Self::jsgraph(this),
                        Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                    ),
                );
                Node::ReplaceInput(
                    node,
                    1,
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        function_template_info.base.base,
                        Self::broker(this),
                    ),
                );
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    2,
                    MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, JSParameterCount(argc)),
                );
                Node::ReplaceInput(node, 3, receiver); // Update receiver input.
                Node::ReplaceInput(node, 6i32.wrapping_add(argc), effect.base.to_Node_ptr()); // Update effect input.
                NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
                return Reducer::Changed(node);
            }
        }
        // TODO(turbofan): Consider introducing a JSCallApiCallback operator for
        // this and lower it during JSGenericLowering, and unify this with the
        // JSNativeContextSpecialization::InlineApiCall method a bit.
        let maybe_callback_data =
            FunctionTemplateInfoRef::callback_data(&raw const function_template_info, Self::broker(this));
        // Check if the function has an associated C++ code to execute.
        if !maybe_callback_data.has_value() {
            // TODO(ishell): consider generating "return undefined" for empty function
            // instead of failing.
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, basic_string<i8>);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 38>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_d009(
                                                op_shl_i8_array_ref::<StdoutStream, 38>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_3.live(), {
                                                            JSHeapBroker::Trace(t_4.p(), Self::broker(this));
                                                            t_4.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"call code for function template info \0"),
                                                ),
                                                function_template_info,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                4632,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Reducer::NoChange();
        }
        // Handles overloaded functions.
        let c_function = GetFastApiCallTarget(Self::broker(this), function_template_info, argc as usize);
        if c_function.address != 0 {
            rt::local!(a, FastApiCallReducerAssembler);
            FastApiCallReducerAssembler::ctor(
                a,
                this,
                node,
                function_template_info,
                c_function,
                receiver,
                shared,
                target,
                argc,
                effect.base.to_Node_ptr(),
            );
            let _a = rt::guard(a);
            let fast_call_subgraph = FastApiCallReducerAssembler::ReduceFastApiCall(a).to_Node_ptr();
            return AdvancedReducer::Replace(fast_call_subgraph);
        }
        // Slow call

        let no_profiling =
            CompilationDependencies::DependOnNoProfilingProtector(JSHeapBroker::dependencies(Self::broker(this)));
        let call_api_callback = Builtins::CallableFor(
            Self::isolate(this),
            if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
        );
        let cid = call_api_callback.descriptor();
        // implicit receiver
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &raw const cid,
            argc.wrapping_add(1),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        let mut api_function =
            ApiFunction::new(FunctionTemplateInfoRef::callback(&raw const function_template_info, Self::broker(this)));
        let function_reference =
            ExternalReference::Create_ApiFunction_ptr(&raw mut api_function, ExternalReference::DIRECT_API_CALL);
        let continuation_frame_state = CreateInlinedApiFunctionFrameState(
            Self::jsgraph(this),
            shared,
            target,
            context,
            receiver,
            frame_state.base.base.to_Node_ptr(),
        );
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<Code>(call_api_callback.code()),
            ),
        );
        Node::ReplaceInput(
            node,
            1,
            MachineGraph::ExternalConstant_ExternalReference(
                Self::jsgraph(this) as *mut MachineGraph,
                function_reference,
            ),
        );
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            2,
            JSGraph::ConstantNoHole(Self::jsgraph(this), argc as f64),
        );
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            3,
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<FunctionTemplateInfo>(FunctionTemplateInfoRef::object(
                    &raw const function_template_info,
                )),
            ),
        );
        Node::ReplaceInput(node, 4, receiver); // Update receiver input.
        // 6 + argc is context input.
        Node::ReplaceInput(node, 5i32.wrapping_add(argc).wrapping_add(1), continuation_frame_state);
        Node::ReplaceInput(node, 5i32.wrapping_add(argc).wrapping_add(2), effect.base.to_Node_ptr());
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
        Reducer::Changed(node)
    }
}

/// Check whether elements aren't mutated; we play it extremely safe here by
/// explicitly checking that {node} is only used by {LoadField} or
/// {LoadElement}.
pub unsafe fn IsSafeArgumentsElements(node: *mut Node) -> bool {
    let range_1 = Node::use_edges(node);
    let mut begin_1 = range_1.begin();
    let end_1 = range_1.end();
    while begin_1.op_ne(end_1) {
        'next: {
            let edge = begin_1.op_deref();
            if !NodeProperties::IsValueEdge(edge) {
                break 'next;
            }
            if Node::opcode(edge.from()) != IrOpcode::kLoadField && Node::opcode(edge.from()) != IrOpcode::kLoadElement
            {
                return false;
            }
        }
        Node_UseEdges_iterator::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn IsCallOrConstructWithSpread(node: *mut Node) -> bool {
    Node::opcode(node) == IrOpcode::kJSCallWithSpread || Node::opcode(node) == IrOpcode::kJSConstructWithSpread
}

pub unsafe fn IsCallWithArrayLikeOrSpread(node: *mut Node) -> bool {
    Node::opcode(node) == IrOpcode::kJSCallWithArrayLike || Node::opcode(node) == IrOpcode::kJSCallWithSpread
}

impl JSCallReducer {
    pub unsafe fn ConvertHoleToUndefined(this: *mut Self, value: *mut Node, kind: ElementsKind) -> *mut Node {
        if kind == HOLEY_DOUBLE_ELEMENTS {
            return TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::ChangeFloat64OrUndefinedOrHoleToTagged(Self::simplified(this)),
                value,
            );
        }
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ConvertTaggedHoleToUndefined(Self::simplified(this)),
            value,
        )
    }

    /// Check whether the given new target value is a constructor function.
    pub unsafe fn CheckIfConstructor(this: *mut Self, construct: *mut Node) {
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(construct);
        let new_target = JSConstructNodeBase::<1004>::new_target(&raw const n).to_Node_ptr();
        let mut control = n.base.base.control();
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsConstructor(Self::simplified(this)),
            new_target,
        );
        let check_branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check,
            control,
        );
        let mut check_fail = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            check_branch,
        );
        check_fail = TFGraph::NewNode_Node_ptr_8c05(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime_usize(
                Self::javascript(this),
                Runtime::kThrowTypeError,
                2,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            ),
            JSGraph::ConstantNoHole(Self::jsgraph(this), message_template::kNotConstructor as f64),
            new_target,
            n.base.base.context(),
            n.base.base.frame_state(),
            n.base.base.effect(),
            check_fail,
        );
        let check_throw = check_fail;
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                check_branch,
            ),
        );
        NodeProperties::ReplaceControlInput(construct, control.base.to_Node_ptr(), 0);
        // Rewire potential exception edges.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(construct, &raw mut on_exception) {
            // Create appropriate {IfException}  and {IfSuccess} nodes.
            let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                check_throw,
                check_fail,
            );
            check_fail = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                check_fail,
            );
            // Join the exception edges.
            let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_exception,
                on_exception,
            );
            let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                if_exception,
                on_exception,
                merge,
            );
            let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                if_exception,
                on_exception,
                merge,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
            Node::ReplaceInput(merge, 1, on_exception);
            Node::ReplaceInput(ephi, 1, on_exception);
            Node::ReplaceInput(phi, 1, on_exception);
        }
        // The above %ThrowTypeError runtime call is an unconditional throw,
        // making it impossible to return a successful completion in this case. We
        // simply connect the successful completion to the graph end.
        let throw_node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Throw(Self::common(this)),
            check_throw,
            check_fail,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            throw_node,
        );
    }
}

pub unsafe fn ShouldUseCallICFeedback(node: *mut Node) -> bool {
    let m = HeapObjectMatcher::new(node);
    if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
        || m.base.base.IsCheckClosure()
        || m.base.base.IsJSCreateClosure()
    {
        // Don't use CallIC feedback when we know the function
        // being called, i.e. either know the closure itself or
        // at least the SharedFunctionInfo.
        return false;
    } else if m.base.base.IsPhi() {
        // Protect against endless loops here.
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(control) == IrOpcode::kLoop || Node::opcode(control) == IrOpcode::kDead {
            return true;
        }
        // Check if {node} is a Phi of nodes which shouldn't
        // use CallIC feedback (not looking through loops).
        let value_input_count = Operator::ValueInputCount(Node::op(m.base.base.node()));
        for n in 0..value_input_count {
            if ShouldUseCallICFeedback(Node::InputAt(node, n)) {
                return true;
            }
        }
        return false;
    }
    true
}

impl JSCallReducer {
    /// Check whether an array has the expected length. Returns the new effect.
    pub unsafe fn CheckArrayLength(
        this: *mut Self,
        array: *mut Node,
        elements_kind: ElementsKind,
        array_length: u32,
        feedback_source: *const FeedbackSource,
        mut effect: Effect,
        control: Control,
    ) -> *mut Node {
        let length = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSArrayLength_ElementsKind(elements_kind),
                ),
                array,
                effect,
                control,
            ),
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            length,
            JSGraph::ConstantNoHole(Self::jsgraph(this), array_length as f64),
        );
        TFGraph::NewNode_Node_ptr_Effect_Control(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckIf(
                Self::simplified(this),
                deoptimize_reason::kArrayLengthChanged,
                feedback_source,
            ),
            check,
            effect,
            control,
        )
    }

    pub unsafe fn ReduceCallOrConstructWithArrayLikeOrSpreadOfCreateArguments(
        this: *mut Self,
        node: *mut Node,
        arguments_list: *mut Node,
        arraylike_or_spread_index: i32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Reduction {
        // Check if {node} is the only value user of {arguments_list} (except for
        // value uses in frame states). If not, we give up for now.
        let range_1 = Node::use_edges(arguments_list);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            'next: {
                let edge = begin_1.op_deref();
                if !NodeProperties::IsValueEdge(edge) {
                    break 'next;
                }
                let user = edge.from();
                match Node::opcode(user) {
                    IrOpcode::kCheckMaps
                    | IrOpcode::kFrameState
                    | IrOpcode::kStateValues
                    | IrOpcode::kReferenceEqual
                    | IrOpcode::kReturn => {
                        // Ignore safe uses that definitely don't mess with the arguments.
                        break 'next;
                    }
                    IrOpcode::kLoadField => {
                        let access = FieldAccessOf(Node::op(user));
                        if (*access).offset as usize == offset_of!(JSArray, length_) {
                            // Ignore uses for arguments#length.
                            const { assert!(offset_of!(JSArray, length_) as i32 == JSStrictArgumentsObject::kLengthOffset) };
                            const { assert!(offset_of!(JSArray, length_) as i32 == JSSloppyArgumentsObject::kLengthOffset) };
                            break 'next;
                        } else if (*access).offset as usize == offset_of!(JSObject, elements_) {
                            // Ignore safe uses for arguments#elements.
                            if IsSafeArgumentsElements(user) {
                                break 'next;
                            }
                        }
                    }
                    IrOpcode::kJSCallWithArrayLike => {
                        // Ignore uses as argumentsList input to calls with array like.
                        if edge.index() == JSCallOrConstructNode::ArgumentIndex(0) {
                            break 'next;
                        }
                    }
                    IrOpcode::kJSConstructWithArrayLike => {
                        // Ignore uses as argumentsList input to calls with array like.
                        if edge.index() == JSCallOrConstructNode::ArgumentIndex(0) {
                            break 'next;
                        }
                    }
                    IrOpcode::kJSCallWithSpread => {
                        // Ignore uses as spread input to calls with spread.
                        let n = JSCallNodeBase::<1000>::compiler_new_Node_ptr_f0610(user);
                        if edge.index() == JSCallOrConstructNode::LastArgumentIndex(&raw const n.base) {
                            break 'next;
                        }
                    }
                    IrOpcode::kJSConstructWithSpread => {
                        // Ignore uses as spread input to construct with spread.
                        let n = JSConstructNodeBase::<1006>::compiler_new_Node_ptr_e2dc7(user);
                        if edge.index() == JSCallOrConstructNode::LastArgumentIndex(&raw const n.base) {
                            break 'next;
                        }
                    }
                    _ => {}
                }
                // We cannot currently reduce the {node} to something better than what
                // it already is, but we might be able to do something about the {node}
                // later, so put it on the waitlist and try again during finalization.
                __Cr_set_Node_ptr_b0570::__Cr_insert_T_986d1(&raw mut (*this).waitlist_, &raw const node);
                return Reducer::NoChange();
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        // Get to the actual frame state from which to extract the arguments;
        // we can only optimize this in case the {node} was already inlined into
        // some other function (and same for the {arguments_list}).
        let type_ = *CreateArgumentsTypeOf(Node::op(arguments_list));
        let frame_state_node = NodeProperties::GetFrameStateInput(arguments_list);
        if Node::opcode(frame_state_node) == IrOpcode::kDeadValue {
            // {arguments_list} may still be on the GraphReducer stack while its
            // FrameState input has already been replaced with DeadValue by
            // DeadCodeElimination.
            return Reducer::NoChange();
        }
        let mut frame_state = FrameState::new(frame_state_node);
        let mut shared = Handle::<SharedFunctionInfo>::new();
        if !FrameStateInfo::shared_info(frame_state.frame_state_info())
            .internal_ToHandle_T_const_64_1503d(&raw mut shared)
        {
            return Reducer::NoChange();
        }
        let formal_parameter_count = SharedFunctionInfoRef::internal_formal_parameter_count_without_receiver_deprecated(
            &MakeRef_SharedFunctionInfo(Self::broker(this), shared),
        );
        if type_ == create_arguments_type::kMappedArguments {
            // Mapped arguments (sloppy mode) that are aliased can only be handled
            // here if there's no side-effect between the {node} and the {arg_array}.
            // TODO(turbofan): Further relax this constraint.
            if formal_parameter_count != 0 {
                let effect = NodeProperties::GetEffectInput(node, 0);
                if !NodeProperties::NoObservableSideEffectBetween(effect, arguments_list) {
                    return Reducer::NoChange();
                }
            }
        }
        // For call/construct with spread, we need to also install a code
        // dependency on the array iterator lookup protector cell to ensure
        // that no one messed with the %ArrayIteratorPrototype%.next method.
        if IsCallOrConstructWithSpread(node) {
            if !CompilationDependencies::DependOnArrayIteratorProtector(Self::dependencies(this)) {
                return Reducer::NoChange();
            }
        }
        // The {arguments_list} input will be removed later, after we are sure
        // we won't return NoChange(), to avoid leaving the node in an invalid state.

        // The index of the first relevant parameter. Only non-zero when looking at
        // rest parameters, in which case it is set to the index of the first rest
        // parameter.
        let start_index: i32 = if type_ == create_arguments_type::kRestParameter { formal_parameter_count } else { 0 };
        // After removing the arraylike or spread object, the argument count is:
        let mut argc = arraylike_or_spread_index.wrapping_sub(JSCallOrConstructNode::FirstArgumentIndex());
        // Check if are spreading to inlined arguments or to the arguments of
        // the outermost function.
        if Node::opcode(frame_state.outer_frame_state()) != IrOpcode::kFrameState {
            // Remove the {arguments_list} input from the {node}.
            Node::RemoveInput(node, arraylike_or_spread_index);
            let op: *const Operator = if IsCallWithArrayLikeOrSpread(node) {
                JSOperatorBuilder::CallForwardVarargs(
                    Self::javascript(this),
                    argc.wrapping_add(
                        JSCallReducer_ReduceCallOrConstructWithArrayLikeOrSpreadOfCreateArguments_kTargetAndReceiver,
                    ) as usize,
                    start_index as u32,
                )
            } else {
                JSOperatorBuilder::ConstructForwardVarargs(
                    Self::javascript(this),
                    argc.wrapping_add(
                        JSCallReducer_ReduceCallOrConstructWithArrayLikeOrSpreadOfCreateArguments_kTargetAndNewTarget,
                    ) as usize,
                    start_index as u32,
                )
            };
            Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndexForArgc(argc));
            NodeProperties::ChangeOp(node, op);
            return Reducer::Changed(node);
        }
        // Get to the actual frame state from which to extract the arguments;
        // we can only optimize this in case the {node} was already inlined into
        // some other function (and same for the {arg_array}).
        let outer_state = FrameState::new(frame_state.outer_frame_state());
        let outer_info = *outer_state.frame_state_info();
        if FrameStateInfo::type_(&raw const outer_info) == frame_state_type::kInlinedExtraArguments {
            // Need to take the parameters from the inlined extra arguments frame state.
            frame_state = outer_state;
        }
        if Node::opcode(frame_state.parameters()) == IrOpcode::kDeadValue {
            return Reducer::NoChange();
        }
        // Remove the {arguments_list} input from the {node}.
        Node::RemoveInput(node, arraylike_or_spread_index);
        // Add the actual parameters to the {node}, skipping the receiver.
        let mut parameters_access = StateValuesAccess::new(frame_state.parameters());
        let mut it = StateValuesAccess::begin_without_receiver_and_skip(&raw mut parameters_access, start_index);
        while !StateValuesAccess_iterator::done(&raw const it) {
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                JSCallOrConstructNode::ArgumentIndex(argc),
                StateValuesAccess_iterator::node(&raw mut it),
            );
            argc = argc.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut it);
        }
        if IsCallWithArrayLikeOrSpread(node) {
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Call(
                    Self::javascript(this),
                    JSCallOrConstructNode::ArityForArgc(argc) as usize,
                    frequency,
                    feedback,
                    convert_receiver_mode::kAny,
                    speculation_mode,
                    feedback_relation,
                ),
            );
            Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node))
        } else {
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Construct(
                    Self::javascript(this),
                    JSCallOrConstructNode::ArityForArgc(argc) as u32,
                    frequency,
                    feedback,
                ),
            );
            // Check whether the given new target value is a constructor function. The
            // replacement {JSConstruct} operator only checks the passed target value
            // but relies on the new target value to be implicitly valid.
            Self::CheckIfConstructor(this, node);
            Reducer::Changed(node).FollowedBy(Self::ReduceJSConstruct(this, node))
        }
    }
}

pub const JSCallReducer_ReduceCallOrConstructWithArrayLikeOrSpreadOfCreateArguments_kTargetAndReceiver: i32 = 2;

pub const JSCallReducer_ReduceCallOrConstructWithArrayLikeOrSpreadOfCreateArguments_kTargetAndNewTarget: i32 = 2;

impl JSCallReducer {
    pub unsafe fn ReduceCallOrConstructWithArrayLikeOrSpread(
        this: *mut Self,
        node: *mut Node,
        argument_count: i32,
        arraylike_or_spread_index: i32,
        frequency: *const CallFrequency,
        feedback_source: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
        target: *mut Node,
        mut effect: Effect,
        control: Control,
    ) -> Reduction {
        // Let's not add instructions to the graph (like e.g., CheckIfConstructor
        // does) if the resulting call might be dead.
        if (*feedback_source).IsValid() {
            let call_feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), feedback_source);
            if (*call_feedback).IsInsufficient() {
                return Self::ReduceForInsufficientFeedback(
                    this,
                    node,
                    deoptimize_reason::kInsufficientTypeFeedbackForCall,
                );
            }
        }
        let arguments_list = NodeProperties::GetValueInput(node, arraylike_or_spread_index);
        if Node::opcode(arguments_list) == IrOpcode::kJSCreateArguments {
            return Self::ReduceCallOrConstructWithArrayLikeOrSpreadOfCreateArguments(
                this,
                node,
                arguments_list,
                arraylike_or_spread_index,
                frequency,
                feedback_source,
                speculation_mode,
                feedback_relation,
            );
        }
        if !(*v8_flags.p()).turbo_optimize_apply.to_bool() {
            return Reducer::NoChange();
        }
        // Optimization of construct nodes not supported yet.
        if !IsCallWithArrayLikeOrSpread(node) {
            return Reducer::NoChange();
        }
        // Avoid deoptimization loops.
        if speculation_mode != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        // Only optimize with array literals and heap constant arrays.
        if Node::opcode(arguments_list) != IrOpcode::kJSCreateLiteralArray
            && Node::opcode(arguments_list) != IrOpcode::kJSCreateEmptyLiteralArray
            && Node::opcode(arguments_list) != IrOpcode::kHeapConstant
        {
            return Reducer::NoChange();
        }
        // For call/construct with spread, we need to also install a code
        // dependency on the array iterator lookup protector cell to ensure
        // that no one messed with the %ArrayIteratorPrototype%.next method.
        if IsCallOrConstructWithSpread(node) {
            if !CompilationDependencies::DependOnArrayIteratorProtector(Self::dependencies(this)) {
                return Reducer::NoChange();
            }
        }
        if Node::opcode(arguments_list) == IrOpcode::kJSCreateEmptyLiteralArray {
            if unordered_set_Node_ptr::count(
                &raw const (*this).generated_calls_with_array_like_or_spread_,
                &raw const node,
            ) != 0
            {
                // Avoid infinite recursion.
                return Reducer::NoChange();
            }
            rt::local!(a, JSCallReducerAssembler);
            JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
            let _a = rt::guard(a);
            let subgraph = JSCallReducerAssembler::ReduceJSCallWithArrayLikeOrSpreadOfEmpty(
                a,
                &raw mut (*this).generated_calls_with_array_like_or_spread_,
            )
            .to_Node_ptr();
            return Self::ReplaceWithSubgraph(this, a, subgraph);
        }
        let mut array_map = __Cr_optional_15d95::<MapRef>::__Cr_new_0c043();
        let array_length: i32;
        if Node::opcode(arguments_list) == IrOpcode::kHeapConstant {
            let m = HeapObjectMatcher::new(arguments_list);
            if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                || !ObjectRef::IsJSArray(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
            {
                return Reducer::NoChange();
            }
            let constant_array = ObjectRef::AsJSArray(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            // Using `length_unsafe` is safe here because we will emit a
            // CheckArrayLength node later to validate the dynamic length at runtime.
            let len_ref = JSArrayRef::length_unsafe(&raw const constant_array, Self::broker(this));
            if !len_ref.has_value()
                || !ObjectRef::IsSmi(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                    &mut len_ref.compiler_op_arrow_const_e4f7d(),
                ))
            {
                return Reducer::NoChange();
            }
            array_length = ObjectRef::AsSmi(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut len_ref.compiler_op_arrow_const_e4f7d(),
            ));
            __Cr_optional_15d95::<MapRef>::__Cr_op_assign_T_444_1bbeb(
                &raw mut array_map,
                HeapObjectRef::map(&raw const constant_array.base.base.base, Self::broker(this)),
            );
        } else {
            // Find array length and elements' kind from the feedback's allocation
            // site's boilerplate JSArray.
            let args_node = JSCreateLiteralOpNode::new(arguments_list);
            let args_params = args_node.Parameters();
            let array_feedback = CreateLiteralParameters::feedback(args_params);
            let feedback = JSHeapBroker::GetFeedbackForArrayOrObjectLiteral(Self::broker(this), array_feedback);
            if (*feedback).IsInsufficient() {
                return Reducer::NoChange();
            }
            let site = (*ProcessedFeedback::AsLiteral(feedback)).base.value();
            if !AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).has_value() {
                return Reducer::NoChange();
            }
            let boilerplate_array = ObjectRef::AsJSArray(OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(
                &mut AllocationSiteRef::boilerplate(&raw const site, Self::broker(this))
                    .compiler_op_arrow_const_649d4(),
            ) as *const ObjectRef);
            array_length =
                ObjectRef::AsSmi(&JSArrayRef::GetBoilerplateLength(&raw const boilerplate_array, Self::broker(this)));
            __Cr_optional_15d95::<MapRef>::__Cr_op_assign_T_444_1bbeb(
                &raw mut array_map,
                HeapObjectRef::map(&raw const boilerplate_array.base.base.base, Self::broker(this)),
            );
        }
        let _cmp = CmpGEImpl_i32_i32(array_length, 0);
        rt::check!(_cmp, V8_Fatal, c"array_length >= 0");
        // We'll replace the arguments_list input with {array_length} element loads.
        let new_argument_count = (array_length as u32).wrapping_add(argument_count as u32).wrapping_sub(1);
        // Do not optimize calls with a large number of arguments.
        // Arbitrarily sets the limit to 32 arguments.
        let kMaxArityForOptimizedFunctionApply: u32 = 32;
        if new_argument_count > kMaxArityForOptimizedFunctionApply {
            return Reducer::NoChange();
        }
        // Determine the array's map.
        if !MapRef::supports_fast_array_iteration(
            __Cr_optional_15d95::<MapRef>::__Cr_op_arrow_020a9(&raw mut array_map),
            Self::broker(this),
        ) {
            return Reducer::NoChange();
        }
        // Check and depend on NoElementsProtector.
        if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        // Remove the {arguments_list} node which will be replaced by a sequence of
        // LoadElement nodes.
        Node::RemoveInput(node, arraylike_or_spread_index);
        // Speculate on that array's map is still equal to the dynamic map of
        // arguments_list; generate a map check.
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckMaps(
                    Self::simplified(this),
                    <Flags<u8>>::base_new_T_a7beb(check_maps_flag::kNone),
                    ZoneCompactSet::<MapRef>::new_MapRef(*__Cr_optional_15d95::<MapRef>::__Cr_op_deref_67575(
                        &raw mut array_map,
                    )),
                    feedback_source,
                ),
                arguments_list,
                effect,
                control,
            ),
        );
        // Speculate on that array's length being equal to the dynamic length of
        // arguments_list; generate a deopt check.
        let elements_kind =
            MapRef::elements_kind(__Cr_optional_15d95::<MapRef>::__Cr_op_arrow_020a9(&raw mut array_map));
        Effect::op_assign(
            &raw mut effect,
            Self::CheckArrayLength(
                this,
                arguments_list,
                elements_kind,
                array_length as u32,
                feedback_source,
                effect,
                control,
            ),
        );
        // Generate N element loads to replace the {arguments_list} node with a set
        // of arguments loaded from it.
        let elements = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSObjectElements()),
                arguments_list,
                effect,
                control,
            ),
        );
        for i in 0..array_length {
            // Load the i-th element from the array.
            let index = JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64);
            let mut load = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadElement(
                        Self::simplified(this),
                        &AccessBuilder::ForFixedArrayElement_ElementsKind(elements_kind),
                    ),
                    elements,
                    index,
                    effect,
                    control,
                ),
            );
            // In "holey" arrays some arguments might be missing and we pass
            // 'undefined' instead.
            if IsHoleyElementsKind(elements_kind) {
                load = Self::ConvertHoleToUndefined(this, load, elements_kind);
            }
            Node::InsertInput(node, TFGraph::zone(Self::graph(this)), arraylike_or_spread_index.wrapping_add(i), load);
        }
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(new_argument_count as i32) as usize,
                frequency,
                feedback_source,
                convert_receiver_mode::kAny,
                speculation_mode,
                call_feedback_relation::kUnrelated,
            ),
        );
        NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
        Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node))
    }

    pub unsafe fn IsBuiltinOrApiFunction(this: *const Self, function: JSFunctionRef) -> bool {
        // TODO(neis): Add a way to check if function template info isn't serialized
        // and add a warning in such cases. Currently we can't tell if function
        // template info doesn't exist or wasn't serialized.
        SharedFunctionInfoRef::HasBuiltinId(&JSFunctionRef::shared(&raw const function, Self::broker(this)))
            || SharedFunctionInfoRef::function_template_info(
                &JSFunctionRef::shared(&raw const function, Self::broker(this)),
                Self::broker(this),
            )
            .has_value()
    }

    pub unsafe fn ReduceJSCall(this: *mut Self, mut node: *mut Node) -> Reduction {
        if JSHeapBroker::StackHasOverflowed(Self::broker(this)) {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let NoChangeOrSoftDeopt = JSCallReducer_ReduceJSCall_Lambda { p, this_: this, node: &raw mut node };
        // Try to specialize JSCall {node}s with constant {target}s.
        let m = HeapObjectMatcher::new(target);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let target_ref = HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base;
            if ObjectRef::IsJSFunction(&raw const target_ref) {
                let function = ObjectRef::AsJSFunction(&raw const target_ref);
                // Don't inline cross native context.
                if !ObjectRef::equals(
                    &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                    Self::native_context(this).base.base.base,
                ) {
                    return Reducer::NoChange();
                }
                let shared = JSFunctionRef::shared(&raw const function, Self::broker(this));
                let mut res = Self::ReduceJSCall_SharedFunctionInfoRef(this, node, shared);
                if !res.Changed() {
                    res = Self::ReduceWasmMethodWrapper(this, node, function, shared);
                }
                if !res.Changed() {
                    return JSCallReducer_ReduceJSCall_Lambda::call(&raw const NoChangeOrSoftDeopt);
                }
                return res;
            } else if ObjectRef::IsJSBoundFunction(&raw const target_ref) {
                let function = ObjectRef::AsJSBoundFunction(&raw const target_ref);
                let bound_this = JSBoundFunctionRef::bound_this(&raw const function, Self::broker(this));
                let convert_mode: ConvertReceiverMode = if ObjectRef::IsNullOrUndefined(&raw const bound_this) {
                    convert_receiver_mode::kNullOrUndefined
                } else {
                    convert_receiver_mode::kNotNullOrUndefined
                };
                // TODO(jgruber): Inline this block below once TryGet is guaranteed to
                // succeed.
                let bound_arguments = JSBoundFunctionRef::bound_arguments(&raw const function, Self::broker(this));
                let bound_arguments_length = FixedArrayBaseRef::length(&raw const bound_arguments.base);
                // receiver
                if (arity as u32).wrapping_add(bound_arguments_length).wrapping_add(1) > Code::kMaxArguments as u32 {
                    return Reducer::NoChange();
                }
                rt::local!(args, base_SmallVector_fb147<*mut Node, 16>);
                <base_SmallVector_fb147<*mut Node, 16>>::ctor::<{ base_kInlineSize_d7631 }>(args);
                let _args = rt::guard(args);
                for i in 0..bound_arguments_length {
                    let maybe_arg = FixedArrayRef::TryGet(&raw const bound_arguments, Self::broker(this), i);
                    if !maybe_arg.has_value() {
                        if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                            {
                                rt::temp!(t_1, StdoutStream);
                                rt::temp!(t_2, basic_string<i8>);
                                StdoutStream::ctor(t_1.p());
                                ostream::__Cr_op_shl_fn_54236(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                                op_shl_i8_array_ref::<StdoutStream, 38>(
                                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                                        op_shl_i8_array_ref::<StdoutStream, 15>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_1.live(), {
                                                                    JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"bound argument\0"),
                                                        ),
                                                        rt::literal(b" (\0"),
                                                    ),
                                                    rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                                ),
                                                rt::literal(b":\0"),
                                            ),
                                            5253,
                                        ),
                                        rt::literal(b")\0"),
                                    ) as *mut ostream,
                                    Some(endl_i8_char_traits_i8),
                                );
                            }
                        }
                        return JSCallReducer_ReduceJSCall_Lambda::call(&raw const NoChangeOrSoftDeopt);
                    }
                    <base_SmallVector_fb147<*mut Node, 16>>::base_emplace_back_T_219_b70d1(
                        args,
                        &mut JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            maybe_arg.compiler_value_const_89a8a(),
                            Self::broker(this),
                        ),
                    );
                }
                // Patch {node} to use [[BoundTargetFunction]] and [[BoundThis]].
                NodeProperties::ReplaceValueInput(
                    node,
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        JSBoundFunctionRef::bound_target_function(&raw const function, Self::broker(this)).base.base,
                        Self::broker(this),
                    ),
                    JSCallNodeBase::<997>::TargetIndex(),
                );
                NodeProperties::ReplaceValueInput(
                    node,
                    JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), bound_this, Self::broker(this)),
                    JSCallNodeBase::<997>::ReceiverIndex(),
                );
                // Insert the [[BoundArguments]] for {node}.
                for i in 0..bound_arguments_length {
                    Node::InsertInput(
                        node,
                        TFGraph::zone(Self::graph(this)),
                        i.wrapping_add(2) as i32,
                        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(args, i as usize),
                    );
                    arity = arity.wrapping_add(1);
                }
                NodeProperties::ChangeOp(
                    node,
                    JSOperatorBuilder::Call(
                        Self::javascript(this),
                        JSCallOrConstructNode::ArityForArgc(arity) as usize,
                        CallParameters::frequency(p),
                        CallParameters::feedback(p),
                        convert_mode,
                        CallParameters::speculation_mode(p),
                        call_feedback_relation::kUnrelated,
                    ),
                );
                // Try to further reduce the JSCall {node}.
                return Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node));
            }
            // Don't mess with other {node}s that have a constant {target}.
            // TODO(bmeurer): Also support proxies here.
            return JSCallReducer_ReduceJSCall_Lambda::call(&raw const NoChangeOrSoftDeopt);
        }
        // If {target} is the result of a JSCreateClosure operation, we can
        // just immediately try to inline based on the SharedFunctionInfo,
        // since TurboFan generally doesn't inline cross-context, and hence
        // the {target} must have the same native context as the call site.
        // Same if the {target} is the result of a CheckClosure operation.
        if Node::opcode(target) == IrOpcode::kJSCreateClosure {
            let mut res =
                Self::ReduceJSCall_SharedFunctionInfoRef(this, node, JSCreateClosureNode::new(target).shared_info());
            if !res.Changed() {
                return JSCallReducer_ReduceJSCall_Lambda::call(&raw const NoChangeOrSoftDeopt);
            }
            return res;
        } else if Node::opcode(target) == IrOpcode::kCheckClosure {
            let cell = MakeRef_FeedbackCell(Self::broker(this), FeedbackCellOf(Node::op(target)));
            let shared = FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
            if !shared.has_value() {
                if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                    {
                        rt::temp!(t_3, StdoutStream);
                        rt::temp!(t_4, basic_string<i8>);
                        StdoutStream::ctor(t_3.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 38>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 23>(
                                                    op_shl_StdoutStream_FeedbackCellRef_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 39>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_3.live(), {
                                                                    JSHeapBroker::Trace(t_4.p(), Self::broker(this));
                                                                    t_4.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"Unable to reduce JSCall. FeedbackCell \0"),
                                                        ),
                                                        cell,
                                                    ),
                                                    rt::literal(b" has no FeedbackVector\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    5306,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return JSCallReducer_ReduceJSCall_Lambda::call(&raw const NoChangeOrSoftDeopt);
            }
            let mut res = Self::ReduceJSCall_SharedFunctionInfoRef(this, node, shared.compiler_op_deref_const_3823a());
            if !res.Changed() {
                return JSCallReducer_ReduceJSCall_Lambda::call(&raw const NoChangeOrSoftDeopt);
            }
            return res;
        }
        // If {target} is the result of a JSCreateBoundFunction operation,
        // we can just fold the construction and call the bound target
        // function directly instead.
        if Node::opcode(target) == IrOpcode::kJSCreateBoundFunction {
            let bound_target_function = NodeProperties::GetValueInput(target, 0);
            let bound_this = NodeProperties::GetValueInput(target, 1);
            let bound_arguments_length = (*CreateBoundFunctionParametersOf(Node::op(target))).arity() as u32;
            // Patch the {node} to use [[BoundTargetFunction]] and [[BoundThis]].
            NodeProperties::ReplaceValueInput(node, bound_target_function, JSCallNodeBase::<997>::TargetIndex());
            NodeProperties::ReplaceValueInput(node, bound_this, JSCallNodeBase::<997>::ReceiverIndex());
            // Insert the [[BoundArguments]] for {node}.
            for i in 0..bound_arguments_length {
                let value = NodeProperties::GetValueInput(target, 2u32.wrapping_add(i) as i32);
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    JSCallOrConstructNode::ArgumentIndex(i as i32),
                    value,
                );
                arity = arity.wrapping_add(1);
            }
            // Update the JSCall operator on {node}.
            let convert_mode: ConvertReceiverMode =
                if NodeProperties::CanBeNullOrUndefined(Self::broker(this), bound_this, effect) {
                    convert_receiver_mode::kAny
                } else {
                    convert_receiver_mode::kNotNullOrUndefined
                };
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Call(
                    Self::javascript(this),
                    JSCallOrConstructNode::ArityForArgc(arity) as usize,
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    convert_mode,
                    CallParameters::speculation_mode(p),
                    call_feedback_relation::kUnrelated,
                ),
            );
            // Try to further reduce the JSCall {node}.
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node));
        }
        if !ShouldUseCallICFeedback(target)
            || CallParameters::feedback_relation(p) == call_feedback_relation::kUnrelated
            || !(*CallParameters::feedback(p)).IsValid()
        {
            return Reducer::NoChange();
        }
        let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), CallParameters::feedback(p));
        if (*feedback).IsInsufficient() {
            return Self::ReduceForInsufficientFeedback(
                this,
                node,
                deoptimize_reason::kInsufficientTypeFeedbackForCall,
            );
        }
        let feedback_target: OptionalRef<HeapObjectRef> =
            if CallParameters::feedback_relation(p) == call_feedback_relation::kTarget {
                CallFeedback::target(ProcessedFeedback::AsCall(feedback))
            } else {
                OptionalRef::<HeapObjectRef>::new_JSFunctionRef(NativeContextRef::function_prototype_apply(
                    &Self::native_context(this),
                    Self::broker(this),
                ))
            };
        if feedback_target.has_value()
            && MapRef::is_callable(&HeapObjectRef::map(
                OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                    &mut feedback_target.compiler_op_arrow_const_7a341(),
                ),
                Self::broker(this),
            ))
        {
            let target_function = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                feedback_target.compiler_op_deref_const_5b020().base,
                Self::broker(this),
            );
            // Check that the {target} is still the {target_function}.
            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                target,
                target_function,
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kWrongCallTarget,
                        &FeedbackSource::new(),
                    ),
                    check,
                    effect,
                    control,
                ),
            );
            // Specialize the JSCall node to the {target_function}.
            NodeProperties::ReplaceValueInput(node, target_function, JSCallNodeBase::<997>::TargetIndex());
            NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
            // Try to further reduce the JSCall {node}.
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node));
        } else if feedback_target.has_value()
            && ObjectRef::IsFeedbackCell(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                &mut feedback_target.compiler_op_arrow_const_7a341(),
            ) as *const ObjectRef)
        {
            let feedback_cell = ObjectRef::AsFeedbackCell(
                &mut feedback_target.compiler_value_const_186cd() as *mut HeapObjectRef as *const ObjectRef
            );
            // TODO(neis): This check seems unnecessary.
            if FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).has_value() {
                // Check that {target} is a closure with given {feedback_cell},
                // which uniquely identifies a given function inside a native context.
                let target_closure = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckClosure(
                            Self::simplified(this),
                            &FeedbackCellRef::object(&raw const feedback_cell),
                        ),
                        target,
                        effect,
                        control,
                    ),
                );
                // Specialize the JSCall node to the {target_closure}.
                NodeProperties::ReplaceValueInput(node, target_closure, JSCallNodeBase::<997>::TargetIndex());
                NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
                // Try to further reduce the JSCall {node}.
                return Reducer::Changed(node).FollowedBy(Self::ReduceJSCall(this, node));
            }
        }
        Reducer::NoChange()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer_ReduceJSCall_Lambda {
    pub p: *const CallParameters,
    pub this_: *mut JSCallReducer,
    pub node: *mut *mut Node,
}

impl JSCallReducer_ReduceJSCall_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Reduction {
        if (*CallParameters::feedback((*this).p)).IsValid() {
            let feedback = JSHeapBroker::GetFeedbackForCall(
                JSCallReducer::broker((*this).this_),
                CallParameters::feedback((*this).p),
            );
            if (*feedback).IsInsufficient() {
                return JSCallReducer::ReduceForInsufficientFeedback(
                    (*this).this_,
                    *(*this).node,
                    deoptimize_reason::kInsufficientTypeFeedbackForCall,
                );
            }
        }
        Reducer::NoChange()
    }
}

impl JSCallReducer {
    pub unsafe fn ReduceJSCall_SharedFunctionInfoRef(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        // Do not reduce calls to functions with break points.
        // If this state changes during background compilation, the compilation
        // job will be aborted from the main thread (see
        // Debug::PrepareFunctionForDebugExecution()).
        if SharedFunctionInfoRef::HasBreakInfo(&raw const shared, Self::broker(this)) {
            return Reducer::NoChange();
        }
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if IsClassConstructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            NodeProperties::ReplaceValueInputs(node, target);
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::CallRuntime_usize(
                    Self::javascript(this),
                    Runtime::kThrowConstructorNonCallableError,
                    1,
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                ),
            );
            return Reducer::Changed(node);
        }
        // Check for known builtin functions.

        let builtin: Builtin = if SharedFunctionInfoRef::HasBuiltinId(&raw const shared) {
            SharedFunctionInfoRef::builtin_id(&raw const shared)
        } else {
            builtin::NoBuiltinId
        };
        match builtin {
            builtin::ArrayConstructor => return Self::ReduceArrayConstructor(this, node),
            builtin::BooleanConstructor => return Self::ReduceBooleanConstructor(this, node),
            builtin::FunctionPrototypeApply => return Self::ReduceFunctionPrototypeApply(this, node),
            builtin::FastFunctionPrototypeBind => return Self::ReduceFunctionPrototypeBind(this, node),
            builtin::FunctionPrototypeCall => return Self::ReduceFunctionPrototypeCall(this, node),
            builtin::FunctionPrototypeHasInstance => return Self::ReduceFunctionPrototypeHasInstance(this, node),
            builtin::ObjectConstructor => return Self::ReduceObjectConstructor(this, node),
            builtin::ObjectCreate => return Self::ReduceObjectCreate(this, node),
            builtin::ObjectGetPrototypeOf => return Self::ReduceObjectGetPrototypeOf(this, node),
            builtin::ObjectIs => return Self::ReduceObjectIs(this, node),
            builtin::ObjectPrototypeGetProto => return Self::ReduceObjectPrototypeGetProto(this, node),
            builtin::ObjectPrototypeHasOwnProperty => return Self::ReduceObjectPrototypeHasOwnProperty(this, node),
            builtin::ObjectPrototypeIsPrototypeOf => return Self::ReduceObjectPrototypeIsPrototypeOf(this, node),
            builtin::ReflectApply => return Self::ReduceReflectApply(this, node),
            builtin::ReflectConstruct => return Self::ReduceReflectConstruct(this, node),
            builtin::ReflectGet => return Self::ReduceReflectGet(this, node),
            builtin::ReflectGetPrototypeOf => return Self::ReduceReflectGetPrototypeOf(this, node),
            builtin::ReflectHas => return Self::ReduceReflectHas(this, node),
            builtin::ArrayForEach => return Self::ReduceArrayForEach(this, node, shared),
            builtin::ArrayPrototypeSort => return Self::ReduceArraySort(this, node, shared),
            builtin::ArrayMap => return Self::ReduceArrayMap(this, node, shared),
            builtin::ArrayFilter => return Self::ReduceArrayFilter(this, node, shared),
            builtin::ArrayReduce => return Self::ReduceArrayReduce(this, node, shared),
            builtin::ArrayReduceRight => return Self::ReduceArrayReduceRight(this, node, shared),
            builtin::ArrayPrototypeFind => return Self::ReduceArrayFind(this, node, shared),
            builtin::ArrayPrototypeFindIndex => return Self::ReduceArrayFindIndex(this, node, shared),
            builtin::ArrayEvery => return Self::ReduceArrayEvery(this, node, shared),
            builtin::ArrayIndexOf => return Self::ReduceArrayIndexOf(this, node),
            builtin::ArrayIncludes => return Self::ReduceArrayIncludes(this, node),
            builtin::ArraySome => return Self::ReduceArraySome(this, node, shared),
            builtin::ArrayPrototypeAt => return Self::ReduceArrayPrototypeAt(this, node),
            builtin::ArrayPrototypePush => return Self::ReduceArrayPrototypePush(this, node),
            builtin::ArrayPrototypePop => return Self::ReduceArrayPrototypePop(this, node),
            // TODO(v8:14409): The current implementation of the inlined
            // ArrayPrototypeShift version doesn't seem to be beneficial and even
            // counter-productive at least for Object ElementsKinds. Disable it until
            // improvements/better heuristics have been implemented.
            // case Builtin::kArrayPrototypeShift:
            //   return ReduceArrayPrototypeShift(node);
            builtin::ArrayPrototypeSlice => return Self::ReduceArrayPrototypeSlice(this, node),
            builtin::ArrayPrototypeEntries => {
                return Self::ReduceArrayIterator(
                    this,
                    node,
                    js_call_reducer_array_iterator_kind::kArrayLike,
                    iteration_kind::kEntries,
                );
            }
            builtin::ArrayPrototypeKeys => {
                return Self::ReduceArrayIterator(
                    this,
                    node,
                    js_call_reducer_array_iterator_kind::kArrayLike,
                    iteration_kind::kKeys,
                );
            }
            builtin::ArrayPrototypeValues => {
                return Self::ReduceArrayIterator(
                    this,
                    node,
                    js_call_reducer_array_iterator_kind::kArrayLike,
                    iteration_kind::kValues,
                );
            }
            builtin::ArrayIteratorPrototypeNext => return Self::ReduceArrayIteratorPrototypeNext(this, node),
            builtin::GeneratorPrototypeNext => return Self::ReduceGeneratorPrototypeNext(this, node),
            builtin::ArrayIsArray => return Self::ReduceArrayIsArray(this, node),
            builtin::ArrayBufferIsView => return Self::ReduceArrayBufferIsView(this, node),
            builtin::DataViewPrototypeGetByteLength => {
                // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
                return Self::ReduceArrayBufferViewByteLengthAccessor(
                    this,
                    node,
                    instance_types::JS_DATA_VIEW_TYPE,
                    builtin,
                );
            }
            builtin::DataViewPrototypeGetByteOffset => {
                // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
                return Self::ReduceArrayBufferViewByteOffsetAccessor(
                    this,
                    node,
                    instance_types::JS_DATA_VIEW_TYPE,
                    builtin,
                );
            }
            builtin::DataViewPrototypeGetUint8 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalUint8Array,
                );
            }
            builtin::DataViewPrototypeGetInt8 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalInt8Array,
                );
            }
            builtin::DataViewPrototypeGetUint16 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalUint16Array,
                );
            }
            builtin::DataViewPrototypeGetInt16 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalInt16Array,
                );
            }
            builtin::DataViewPrototypeGetUint32 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalUint32Array,
                );
            }
            builtin::DataViewPrototypeGetInt32 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalInt32Array,
                );
            }
            builtin::DataViewPrototypeGetFloat16 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalFloat16Array,
                );
            }
            builtin::DataViewPrototypeGetFloat32 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalFloat32Array,
                );
            }
            builtin::DataViewPrototypeGetFloat64 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalFloat64Array,
                );
            }
            builtin::DataViewPrototypeGetBigInt64 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalBigInt64Array,
                );
            }
            builtin::DataViewPrototypeGetBigUint64 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kGet,
                    kExternalBigUint64Array,
                );
            }
            builtin::DataViewPrototypeSetUint8 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalUint8Array,
                );
            }
            builtin::DataViewPrototypeSetInt8 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalInt8Array,
                );
            }
            builtin::DataViewPrototypeSetUint16 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalUint16Array,
                );
            }
            builtin::DataViewPrototypeSetInt16 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalInt16Array,
                );
            }
            builtin::DataViewPrototypeSetUint32 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalUint32Array,
                );
            }
            builtin::DataViewPrototypeSetInt32 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalInt32Array,
                );
            }
            builtin::DataViewPrototypeSetFloat16 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalFloat16Array,
                );
            }
            builtin::DataViewPrototypeSetFloat32 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalFloat32Array,
                );
            }
            builtin::DataViewPrototypeSetFloat64 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalFloat64Array,
                );
            }
            builtin::DataViewPrototypeSetBigInt64 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalBigInt64Array,
                );
            }
            builtin::DataViewPrototypeSetBigUint64 => {
                return Self::ReduceDataViewAccess(
                    this,
                    node,
                    js_call_reducer_data_view_access::kSet,
                    kExternalBigUint64Array,
                );
            }
            builtin::DatePrototypeGetFullYear => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kYear),
            builtin::DatePrototypeGetMonth => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kMonth),
            builtin::DatePrototypeGetDate => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kDay),
            builtin::DatePrototypeGetDay => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kWeekday),
            builtin::DatePrototypeGetHours => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kHour),
            builtin::DatePrototypeGetMinutes => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kMinute),
            builtin::DatePrototypeGetSeconds => return Self::ReduceDatePrototypeGetField(this, node, JSDate::kSecond),
            builtin::TypedArrayPrototypeByteLength => {
                return Self::ReduceArrayBufferViewByteLengthAccessor(
                    this,
                    node,
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    builtin,
                );
            }
            builtin::TypedArrayPrototypeByteOffset => {
                return Self::ReduceArrayBufferViewByteOffsetAccessor(
                    this,
                    node,
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    builtin,
                );
            }
            builtin::TypedArrayPrototypeLength => return Self::ReduceTypedArrayPrototypeLength(this, node),
            builtin::TypedArrayPrototypeToStringTag => return Self::ReduceTypedArrayPrototypeToStringTag(this, node),
            builtin::MathAbs => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberAbs(Self::simplified(this)));
            }
            builtin::MathAcos => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberAcos(Self::simplified(this)));
            }
            builtin::MathAcosh => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberAcosh(Self::simplified(this)),
                );
            }
            builtin::MathAsin => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberAsin(Self::simplified(this)));
            }
            builtin::MathAsinh => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberAsinh(Self::simplified(this)),
                );
            }
            builtin::MathAtan => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberAtan(Self::simplified(this)));
            }
            builtin::MathAtanh => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberAtanh(Self::simplified(this)),
                );
            }
            builtin::MathCbrt => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberCbrt(Self::simplified(this)));
            }
            builtin::MathCeil => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberCeil(Self::simplified(this)));
            }
            builtin::MathCos => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberCos(Self::simplified(this)));
            }
            builtin::MathCosh => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberCosh(Self::simplified(this)));
            }
            builtin::MathExp => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberExp(Self::simplified(this)));
            }
            builtin::MathExpm1 => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberExpm1(Self::simplified(this)),
                );
            }
            builtin::MathFloor => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberFloor(Self::simplified(this)),
                );
            }
            builtin::MathFround => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberFround(Self::simplified(this)),
                );
            }
            builtin::MathLog => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberLog(Self::simplified(this)));
            }
            builtin::MathLog1p => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberLog1p(Self::simplified(this)),
                );
            }
            builtin::MathLog10 => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberLog10(Self::simplified(this)),
                );
            }
            builtin::MathLog2 => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberLog2(Self::simplified(this)));
            }
            builtin::MathRound => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberRound(Self::simplified(this)),
                );
            }
            builtin::MathSign => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberSign(Self::simplified(this)));
            }
            builtin::MathSin => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberSin(Self::simplified(this)));
            }
            builtin::MathSinh => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberSinh(Self::simplified(this)));
            }
            builtin::MathSqrt => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberSqrt(Self::simplified(this)));
            }
            builtin::MathTan => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberTan(Self::simplified(this)));
            }
            builtin::MathTanh => {
                return Self::ReduceMathUnary(this, node, SimplifiedOperatorBuilder::NumberTanh(Self::simplified(this)));
            }
            builtin::MathTrunc => {
                return Self::ReduceMathUnary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberTrunc(Self::simplified(this)),
                );
            }
            builtin::MathAtan2 => {
                return Self::ReduceMathBinary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberAtan2(Self::simplified(this)),
                );
            }
            builtin::MathPow => {
                return Self::ReduceMathBinary(this, node, SimplifiedOperatorBuilder::NumberPow(Self::simplified(this)));
            }
            builtin::MathClz32 => return Self::ReduceMathClz32(this, node),
            builtin::MathImul => return Self::ReduceMathImul(this, node),
            builtin::MathMax => {
                return Self::ReduceMathMinMax(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), -f64::INFINITY),
                );
            }
            builtin::MathMin => {
                return Self::ReduceMathMinMax(
                    this,
                    node,
                    SimplifiedOperatorBuilder::NumberMin(Self::simplified(this)),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), f64::INFINITY),
                );
            }
            builtin::NumberIsFinite => return Self::ReduceNumberIsFinite(this, node),
            builtin::NumberIsInteger => return Self::ReduceNumberIsInteger(this, node),
            builtin::NumberIsSafeInteger => return Self::ReduceNumberIsSafeInteger(this, node),
            builtin::NumberIsNaN => return Self::ReduceNumberIsNaN(this, node),
            builtin::NumberParseInt => return Self::ReduceNumberParseInt(this, node),
            builtin::GlobalIsFinite => return Self::ReduceGlobalIsFinite(this, node),
            builtin::GlobalIsNaN => return Self::ReduceGlobalIsNaN(this, node),
            builtin::MapPrototypeGet => return Self::ReduceMapPrototypeGet(this, node),
            builtin::MapPrototypeHas => return Self::ReduceMapPrototypeHas(this, node),
            builtin::WeakMapPrototypeGet => return Self::ReduceWeakMapPrototypeGet(this, node),
            builtin::SetPrototypeHas => return Self::ReduceSetPrototypeHas(this, node),
            builtin::RegExpPrototypeTest => return Self::ReduceRegExpPrototypeTest(this, node),
            builtin::ReturnReceiver => return Self::ReduceReturnReceiver(this, node),
            builtin::StringPrototypeIndexOf => {
                return Self::ReduceStringPrototypeIndexOfIncludes(
                    this,
                    node,
                    js_call_reducer_string_index_of_includes_variant::kIndexOf,
                );
            }
            builtin::StringPrototypeIncludes => {
                return Self::ReduceStringPrototypeIndexOfIncludes(
                    this,
                    node,
                    js_call_reducer_string_index_of_includes_variant::kIncludes,
                );
            }
            builtin::StringPrototypeCharAt => return Self::ReduceStringPrototypeCharAt(this, node),
            builtin::StringPrototypeCharCodeAt => return Self::ReduceStringPrototypeStringCharCodeAt(this, node),
            builtin::StringPrototypeCodePointAt => return Self::ReduceStringPrototypeStringCodePointAt(this, node),
            builtin::StringPrototypeSubstring => return Self::ReduceStringPrototypeSubstring(this, node),
            builtin::StringPrototypeSlice => return Self::ReduceStringPrototypeSlice(this, node),
            builtin::StringPrototypeSubstr => return Self::ReduceStringPrototypeSubstr(this, node),
            builtin::StringPrototypeStartsWith => return Self::ReduceStringPrototypeStartsWith(this, node),
            builtin::StringPrototypeEndsWith => return Self::ReduceStringPrototypeEndsWith(this, node),
            builtin::StringPrototypeLocaleCompareIntl => {
                return Self::ReduceStringPrototypeLocaleCompareIntl(this, node);
            }
            builtin::StringPrototypeToLowerCaseIntl => return Self::ReduceStringPrototypeToLowerCaseIntl(this, node),
            builtin::StringPrototypeToUpperCaseIntl => return Self::ReduceStringPrototypeToUpperCaseIntl(this, node),
            builtin::StringFromCharCode => return Self::ReduceStringFromCharCode(this, node),
            builtin::StringFromCodePoint => return Self::ReduceStringFromCodePoint(this, node),
            builtin::StringPrototypeIterator => return Self::ReduceStringPrototypeIterator(this, node),
            builtin::StringIteratorPrototypeNext => return Self::ReduceStringIteratorPrototypeNext(this, node),
            builtin::StringPrototypeConcat => return Self::ReduceStringPrototypeConcat(this, node),
            builtin::TypedArrayPrototypeEntries => {
                return Self::ReduceArrayIterator(
                    this,
                    node,
                    js_call_reducer_array_iterator_kind::kTypedArray,
                    iteration_kind::kEntries,
                );
            }
            builtin::TypedArrayPrototypeKeys => {
                return Self::ReduceArrayIterator(
                    this,
                    node,
                    js_call_reducer_array_iterator_kind::kTypedArray,
                    iteration_kind::kKeys,
                );
            }
            builtin::TypedArrayPrototypeValues => {
                return Self::ReduceArrayIterator(
                    this,
                    node,
                    js_call_reducer_array_iterator_kind::kTypedArray,
                    iteration_kind::kValues,
                );
            }
            builtin::PromisePrototypeCatch => return Self::ReducePromisePrototypeCatch(this, node),
            builtin::PromisePrototypeFinally => return Self::ReducePromisePrototypeFinally(this, node),
            builtin::PromisePrototypeThen => return Self::ReducePromisePrototypeThen(this, node),
            builtin::PromiseResolveTrampoline => return Self::ReducePromiseResolveTrampoline(this, node),
            builtin::MapPrototypeEntries => {
                return Self::ReduceCollectionIteration(this, node, collection_kind::kMap, iteration_kind::kEntries);
            }
            builtin::MapPrototypeKeys => {
                return Self::ReduceCollectionIteration(this, node, collection_kind::kMap, iteration_kind::kKeys);
            }
            builtin::MapPrototypeGetSize => {
                return Self::ReduceCollectionPrototypeSize(this, node, collection_kind::kMap);
            }
            builtin::MapPrototypeValues => {
                return Self::ReduceCollectionIteration(this, node, collection_kind::kMap, iteration_kind::kValues);
            }
            builtin::MapIteratorPrototypeNext => {
                return Self::ReduceCollectionIteratorPrototypeNext(
                    this,
                    node,
                    OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205,
                    Handle::<HeapObject>::new_T_172::<OrderedHashMap>(
                        FactoryBase::<Factory>::internal_empty_ordered_hash_map_51a6d(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    instance_types::FIRST_JS_MAP_ITERATOR_TYPE,
                    instance_types::LAST_JS_MAP_ITERATOR_TYPE,
                );
            }
            builtin::SetPrototypeEntries => {
                return Self::ReduceCollectionIteration(this, node, collection_kind::kSet, iteration_kind::kEntries);
            }
            builtin::SetPrototypeGetSize => {
                return Self::ReduceCollectionPrototypeSize(this, node, collection_kind::kSet);
            }
            builtin::SetPrototypeValues => {
                return Self::ReduceCollectionIteration(this, node, collection_kind::kSet, iteration_kind::kValues);
            }
            builtin::SetIteratorPrototypeNext => {
                return Self::ReduceCollectionIteratorPrototypeNext(
                    this,
                    node,
                    OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9,
                    Handle::<HeapObject>::new_T_172::<OrderedHashSet>(
                        FactoryBase::<Factory>::internal_empty_ordered_hash_set_327ed(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    instance_types::FIRST_JS_SET_ITERATOR_TYPE,
                    instance_types::LAST_JS_SET_ITERATOR_TYPE,
                );
            }
            builtin::DatePrototypeGetTime => return Self::ReduceDatePrototypeGetTime(this, node),
            builtin::DateNow => return Self::ReduceDateNow(this, node),
            builtin::NumberConstructor => return Self::ReduceNumberConstructor(this, node),
            builtin::BigIntConstructor => return Self::ReduceBigIntConstructor(this, node),
            builtin::BigIntAsIntN | builtin::BigIntAsUintN => return Self::ReduceBigIntAsN(this, node, builtin),
            builtin::GetContinuationPreservedEmbedderData => {
                return Self::ReduceGetContinuationPreservedEmbedderData(this, node);
            }
            builtin::SetContinuationPreservedEmbedderData => {
                return Self::ReduceSetContinuationPreservedEmbedderData(this, node);
            }
            _ => {}
        }
        if SharedFunctionInfoRef::function_template_info(&raw const shared, Self::broker(this)).has_value() {
            return Self::ReduceCallApiFunction(this, node, shared);
        }
        if base_op_and_T_T_26ac5(Self::flags(this), Self::kInlineJSToWasmCalls).to_u32() != 0 {
            // Read the trusted object only once and pass it into
            // `ReduceCallWasmFunction` to ensure a consistent view on it.
            let trusted_data = SharedFunctionInfo::GetTrustedData(
                SharedFunctionInfoRef::object(&raw const shared).internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(Self::isolate(this)),
            );
            let mut function_data = <internal_Tagged_c3d49<WasmExportedFunctionData>>::new();
            if TryCast_d8c6(trusted_data, &raw mut function_data) {
                return Self::ReduceCallWasmFunction(this, node, shared, function_data);
            }
        }
        Reducer::NoChange()
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn ReduceJSCallWithArrayLikeOrSpreadOfEmpty(
        this: *mut Self,
        mut generated_calls_with_array_like_or_spread: *mut unordered_set_Node_ptr,
    ) -> TNode<Object> {
        let mut n = JSCallWithArrayLikeOrSpreadNode::new(Self::node_ptr(this));
        let p = JSCallWithArrayLikeOrSpreadNode::Parameters(&raw const n);
        let arguments_list = JSCallOrConstructNode::LastArgument(&raw const n.base);
        // Check that arguments_list's prototype is still an array prototype.
        let map = JSGraphAssembler::LoadMap(
            this as *mut JSGraphAssembler,
            TNode::<HeapObject>::UncheckedCast(arguments_list.to_Node_ptr()),
        );
        let proto = TNode::<HeapObject>::UncheckedCast(JSGraphAssembler::LoadField(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForMapPrototype(),
            map.to_Node_ptr(),
        ));
        let initial_array_prototype = JSGraphAssembler::HeapConstant(
            this as *mut JSGraphAssembler,
            Handle::<HeapObject>::new_T_172::<JSObject>(JSObjectRef::object(
                &NativeContextRef::initial_array_prototype(
                    &JSHeapBroker::target_native_context(JSGraphAssembler::broker(this as *const JSGraphAssembler)),
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                ),
            )),
        );
        let check = JSGraphAssembler::ReferenceEqual(
            this as *mut JSGraphAssembler,
            TNode::<Object>::new_T::<HeapObject>(proto),
            TNode::<Object>::new_T::<HeapObject>(initial_array_prototype),
        );
        JSGraphAssembler::CheckIf(
            this as *mut JSGraphAssembler,
            check.to_Node_ptr(),
            deoptimize_reason::kWrongMap,
            CallParameters::feedback(p),
        );
        // Turn the JSCallWithArrayLike or JSCallWithSpread roughly into:
        //
        //      "arguments_list array is still empty?"
        //               |
        //               |
        //            Branch
        //           /      \
        //          /        \
        //      IfTrue      IfFalse
        //         |          |
        //         |          |
        //      JSCall    JSCallWithArrayLike/JSCallWithSpread
        //          \        /
        //           \      /
        //            Merge

        let length = TNode_Number::UncheckedCast(JSGraphAssembler::LoadField(
            this as *mut JSGraphAssembler,
            &AccessBuilder::ForJSArrayLength_ElementsKind(NO_ELEMENTS),
            arguments_list.to_Node_ptr(),
        ));
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Object, Boolean>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
            JSGraphAssembler::SelectIf_Object(
                t_1.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::NumberEqual(
                    this as *mut JSGraphAssembler,
                    length,
                    JSGraphAssembler::ZeroConstant(this as *mut JSGraphAssembler),
                ),
            );
            JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Value_7bb47::<{ PhiMachineRepresentationOf_Object }>(
                JSGraphAssembler_IfBuilder1::<Object, Boolean>::ExpectFalse(JSGraphAssembler_IfBuilder1::<
                    Object,
                    Boolean,
                >::compiler_Else_function_fn_ref_dc19d(
                    JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_Then_function_fn_ref_c9da7(t_1.live(), {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_fa9a7(
                            t_2.p(),
                            JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892 {
                                this_: this,
                                n: &raw mut n,
                                p,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_6b25a(
                            t_3.p(),
                            JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901 {
                                this_: this,
                                generated_calls_with_array_like_or_spread:
                                    &raw mut generated_calls_with_array_like_or_spread,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892 {
    pub this_: *mut JSCallReducerAssembler,
    pub n: *mut JSCallWithArrayLikeOrSpreadNode,
    pub p: *const CallParameters,
}

impl JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let call = JSCallReducerAssembler::CopyNode((*this).this_);
        Node::RemoveInput(
            call.to_Node_ptr(),
            JSCallOrConstructNode::LastArgumentIndex((*this).n as *const JSCallOrConstructNode),
        );
        NodeProperties::ChangeOp(
            call.to_Node_ptr(),
            JSOperatorBuilder::Call(
                JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                CallParameters::arity((*this).p).wrapping_sub(1),
                CallParameters::frequency((*this).p),
                CallParameters::feedback((*this).p),
                CallParameters::convert_mode((*this).p),
                CallParameters::speculation_mode((*this).p),
                CallParameters::feedback_relation((*this).p),
            ),
        );
        call
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901 {
    pub this_: *mut JSCallReducerAssembler,
    pub generated_calls_with_array_like_or_spread: *mut *mut unordered_set_Node_ptr,
}

impl JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let call = JSCallReducerAssembler::CopyNode((*this).this_);
        unordered_set_Node_ptr::__Cr_insert_T_f7975(
            *(*this).generated_calls_with_array_like_or_spread,
            &mut call.to_Node_ptr(),
        );
        call
    }
}

/// Check if the target is a class constructor.
/// We need to check all cases where the target will be typed as Function
/// to prevent later optimizations from using the CallFunction trampoline,
/// skipping the instance type check.
pub unsafe fn TargetIsClassConstructor(node: *mut Node, broker: *mut JSHeapBroker) -> bool {
    let target = NodeProperties::GetValueInput(node, 0);
    let mut shared = OptionalRef::<SharedFunctionInfoRef>::new();
    let m = HeapObjectMatcher::new(target);
    if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
        let target_ref = HeapObjectMatcher::Ref(&raw const m, broker).base;
        if ObjectRef::IsJSFunction(&raw const target_ref) {
            let function = ObjectRef::AsJSFunction(&raw const target_ref);
            shared = OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(JSFunctionRef::shared(
                &raw const function,
                broker,
            ));
        }
    } else if Node::opcode(target) == IrOpcode::kJSCreateClosure {
        shared = OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(
            JSCreateClosureNode::new(target).shared_info(),
        );
    } else if Node::opcode(target) == IrOpcode::kCheckClosure {
        let cell = MakeRef_FeedbackCell(broker, FeedbackCellOf(Node::op(target)));
        shared = FeedbackCellRef::shared_function_info(&raw const cell, broker);
    }
    if shared.has_value()
        && IsClassConstructor(SharedFunctionInfoRef::kind(
            OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::op_arrow(
                &mut shared.compiler_op_arrow_const_f554e(),
            ),
        ))
    {
        return true;
    }
    false
}

impl JSCallReducer {
    pub unsafe fn ReduceJSCallWithArrayLike(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<999>::compiler_new_Node_ptr_3024e(node);
        let p = JSCallNodeBase::<999>::Parameters(&raw const n);
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if TargetIsClassConstructor(node, Self::broker(this)) {
            return Reducer::NoChange();
        }
        let mut maybe_result = Self::TryReduceJSCallMathMinMaxWithArrayLike(this, node);
        if maybe_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return *__Cr_optional_15d95::<Reduction>::__Cr_value_f7c19(&raw mut maybe_result);
        }
        Self::ReduceCallOrConstructWithArrayLikeOrSpread(
            this,
            node,
            JSCallNodeBase::<999>::compiler_ArgumentCount_const_fe339(&raw const n),
            JSCallOrConstructNode::LastArgumentIndex(&raw const n.base),
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            CallParameters::speculation_mode(p),
            CallParameters::feedback_relation(p),
            JSCallNodeBase::<999>::target(&raw const n).to_Node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn ReduceJSCallWithSpread(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<1000>::compiler_new_Node_ptr_f0610(node);
        let p = JSCallNodeBase::<1000>::Parameters(&raw const n);
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if TargetIsClassConstructor(node, Self::broker(this)) {
            return Reducer::NoChange();
        }
        Self::ReduceCallOrConstructWithArrayLikeOrSpread(
            this,
            node,
            JSCallNodeBase::<1000>::compiler_ArgumentCount_const_d0897(&raw const n),
            JSCallOrConstructNode::LastArgumentIndex(&raw const n.base),
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            CallParameters::speculation_mode(p),
            CallParameters::feedback_relation(p),
            JSCallNodeBase::<1000>::target(&raw const n).to_Node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn ReduceJSConstruct(this: *mut Self, node: *mut Node) -> Reduction {
        if JSHeapBroker::StackHasOverflowed(Self::broker(this)) {
            return Reducer::NoChange();
        }
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node);
        let p = JSConstructNodeBase::<1004>::Parameters(&raw const n);
        let mut arity = ConstructParameters::arity_without_implicit_args(p);
        let target = JSConstructNodeBase::<1004>::target(&raw const n).to_Node_ptr();
        let new_target = JSConstructNodeBase::<1004>::new_target(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if (*ConstructParameters::feedback(p)).IsValid() {
            let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), ConstructParameters::feedback(p));
            if (*feedback).IsInsufficient() {
                return Self::ReduceForInsufficientFeedback(
                    this,
                    node,
                    deoptimize_reason::kInsufficientTypeFeedbackForConstruct,
                );
            }
            let feedback_target = CallFeedback::target(ProcessedFeedback::AsCall(feedback));
            if feedback_target.has_value()
                && ObjectRef::IsAllocationSite(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                    &mut feedback_target.compiler_op_arrow_const_7a341(),
                ) as *const ObjectRef)
            {
                // The feedback is an AllocationSite, which means we have called the
                // Array function and collected transition feedback for the resulting
                // arrays.  This has to be kept in sync with the implementation in
                // Ignition.

                let array_function = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NativeContextRef::array_function(&Self::native_context(this), Self::broker(this))
                        .base
                        .base
                        .base
                        .base,
                    Self::broker(this),
                );
                // Check that the {target} is still the {array_function}.
                let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    target,
                    array_function,
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckIf(
                            Self::simplified(this),
                            deoptimize_reason::kWrongCallTarget,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
                // Turn the {node} into a {JSCreateArray} call.
                NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
                // TODO(jgruber): What we really want to check here is the layout of
                // CreateArray, not JSConstructNode. Coincidentally, the NewTargetIndex
                // also 1 there.
                Node::ReplaceInput(node, JSConstructNodeBase::<1004>::NewTargetIndex(), array_function);
                Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                NodeProperties::ChangeOp(
                    node,
                    JSOperatorBuilder::CreateArray(
                        Self::javascript(this),
                        arity as usize,
                        OptionalRef::<AllocationSiteRef>::new_AllocationSiteRef(ObjectRef::AsAllocationSite(
                            OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                                &mut feedback_target.compiler_op_arrow_const_7a341(),
                            ) as *const ObjectRef,
                        )),
                        &FeedbackSource::new(),
                    ),
                );
                return Reducer::Changed(node);
            } else if feedback_target.has_value()
                && !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
                    &HeapObjectMatcher::new(new_target).base,
                )
                && MapRef::is_constructor(&HeapObjectRef::map(
                    OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                        &mut feedback_target.compiler_op_arrow_const_7a341(),
                    ),
                    Self::broker(this),
                ))
            {
                let new_target_feedback = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    feedback_target.compiler_op_deref_const_5b020().base,
                    Self::broker(this),
                );
                // Check that the {new_target} is still the {new_target_feedback}.
                let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    new_target,
                    new_target_feedback,
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckIf(
                            Self::simplified(this),
                            deoptimize_reason::kWrongCallTarget,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
                // Specialize the JSConstruct node to the {new_target_feedback}.
                Node::ReplaceInput(node, JSConstructNodeBase::<1004>::NewTargetIndex(), new_target_feedback);
                NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
                if target == new_target {
                    Node::ReplaceInput(node, JSConstructNodeBase::<1004>::TargetIndex(), new_target_feedback);
                }
                // Try to further reduce the JSConstruct {node}.
                return Reducer::Changed(node).FollowedBy(Self::ReduceJSConstruct(this, node));
            }
        }
        // Try to specialize JSConstruct {node}s with constant {target}s.
        let m = HeapObjectMatcher::new(target);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let target_ref = HeapObjectMatcher::Ref(&raw const m, Self::broker(this));
            // Raise a TypeError if the {target} is not a constructor.
            if !MapRef::is_constructor(&HeapObjectRef::map(&raw const target_ref, Self::broker(this))) {
                NodeProperties::ReplaceValueInputs(node, target);
                NodeProperties::ChangeOp(
                    node,
                    JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kThrowConstructedNonConstructable),
                );
                return Reducer::Changed(node);
            }
            if ObjectRef::IsJSFunction(&raw const target_ref.base) {
                let function = ObjectRef::AsJSFunction(&raw const target_ref.base);
                // Do not reduce constructors with break points.
                // If this state changes during background compilation, the compilation
                // job will be aborted from the main thread (see
                // Debug::PrepareFunctionForDebugExecution()).
                let sfi = JSFunctionRef::shared(&raw const function, Self::broker(this));
                if SharedFunctionInfoRef::HasBreakInfo(&raw const sfi, Self::broker(this)) {
                    return Reducer::NoChange();
                }
                // Don't inline cross native context.
                if !ObjectRef::equals(
                    &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                    Self::native_context(this).base.base.base,
                ) {
                    return Reducer::NoChange();
                }
                // Check for known builtin functions.
                let builtin: Builtin = if SharedFunctionInfoRef::HasBuiltinId(&raw const sfi) {
                    SharedFunctionInfoRef::builtin_id(&raw const sfi)
                } else {
                    builtin::NoBuiltinId
                };
                match builtin {
                    builtin::ArrayConstructor => {
                        // Turn the {node} into a {JSCreateArray} call.
                        // TODO(bmeurer): Deal with Array subclasses here.
                        // TODO(jgruber): What we really want to check here is the layout of
                        // CreateArray, not JSConstructNode. Coincidentally, the
                        // NewTargetIndex also 1 there. Also, there's no point in the
                        // ReplaceInput call below since it replaces new_target with itself.
                        Node::ReplaceInput(node, JSConstructNodeBase::<1004>::NewTargetIndex(), new_target);
                        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                        NodeProperties::ChangeOp(
                            node,
                            JSOperatorBuilder::CreateArray(
                                Self::javascript(this),
                                arity as usize,
                                OptionalRef::<AllocationSiteRef>::new_nullopt_t(nullopt),
                                ConstructParameters::feedback(p),
                            ),
                        );
                        return Reducer::Changed(node);
                    }
                    builtin::ObjectConstructor => {
                        // If no value is passed, we can immediately lower to a simple
                        // JSCreate and don't need to do any massaging of the {node}.
                        if arity == 0 {
                            Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                            NodeProperties::ChangeOp(node, JSOperatorBuilder::Create(Self::javascript(this)));
                            return Reducer::Changed(node);
                        }
                        // If {target} is not the same as {new_target} (i.e. the Object
                        // constructor), {value} will be ignored and therefore we can lower
                        // to {JSCreate}. See https://tc39.es/ecma262/#sec-object-value.
                        let mnew_target = HeapObjectMatcher::new(new_target);
                        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
                            &raw const mnew_target.base,
                        ) && !ObjectRef::equals(
                            &HeapObjectMatcher::Ref(&raw const mnew_target, Self::broker(this)).base,
                            function.base.base.base.base,
                        ) {
                            // Drop the value inputs.
                            Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
                            let mut i = JSConstructNodeBase::<1004>::compiler_ArgumentCount_const_394ce(&raw const n)
                                .wrapping_sub(1);
                            while i >= 0 {
                                Node::RemoveInput(node, JSCallOrConstructNode::ArgumentIndex(i));
                                i -= 1;
                            }
                            NodeProperties::ChangeOp(node, JSOperatorBuilder::Create(Self::javascript(this)));
                            return Reducer::Changed(node);
                        }
                    }
                    builtin::PromiseConstructor => return Self::ReducePromiseConstructor(this, node),
                    builtin::StringConstructor => return Self::ReduceStringConstructor(this, node, function),
                    builtin::TypedArrayConstructor => {
                        return Self::ReduceTypedArrayConstructor(
                            this,
                            node,
                            JSFunctionRef::shared(&raw const function, Self::broker(this)),
                        );
                    }
                    _ => {}
                }
            } else if ObjectRef::IsJSBoundFunction(&raw const target_ref.base) {
                let function = ObjectRef::AsJSBoundFunction(&raw const target_ref.base);
                let bound_target_function =
                    JSBoundFunctionRef::bound_target_function(&raw const function, Self::broker(this));
                let bound_arguments = JSBoundFunctionRef::bound_arguments(&raw const function, Self::broker(this));
                let bound_arguments_length = FixedArrayBaseRef::length(&raw const bound_arguments.base);
                // TODO(jgruber): Inline this block below once TryGet is guaranteed to
                // succeed.
                rt::local!(args, base_SmallVector_fb147<*mut Node, 16>);
                <base_SmallVector_fb147<*mut Node, 16>>::ctor::<{ base_kInlineSize_d7631 }>(args);
                let _args = rt::guard(args);
                for i in 0..bound_arguments_length {
                    let maybe_arg = FixedArrayRef::TryGet(&raw const bound_arguments, Self::broker(this), i);
                    if !maybe_arg.has_value() {
                        if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                            {
                                rt::temp!(t_1, StdoutStream);
                                rt::temp!(t_2, basic_string<i8>);
                                StdoutStream::ctor(t_1.p());
                                ostream::__Cr_op_shl_fn_54236(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                                op_shl_i8_array_ref::<StdoutStream, 38>(
                                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                                        op_shl_i8_array_ref::<StdoutStream, 15>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_1.live(), {
                                                                    JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"bound argument\0"),
                                                        ),
                                                        rt::literal(b" (\0"),
                                                    ),
                                                    rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                                ),
                                                rt::literal(b":\0"),
                                            ),
                                            6147,
                                        ),
                                        rt::literal(b")\0"),
                                    ) as *mut ostream,
                                    Some(endl_i8_char_traits_i8),
                                );
                            }
                        }
                        return Reducer::NoChange();
                    }
                    <base_SmallVector_fb147<*mut Node, 16>>::base_emplace_back_T_219_b70d1(
                        args,
                        &mut JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            maybe_arg.compiler_value_const_89a8a(),
                            Self::broker(this),
                        ),
                    );
                }
                // Patch {node} to use [[BoundTargetFunction]].
                Node::ReplaceInput(
                    node,
                    JSConstructNodeBase::<1004>::TargetIndex(),
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        bound_target_function.base.base,
                        Self::broker(this),
                    ),
                );
                // Patch {node} to use [[BoundTargetFunction]]
                // as new.target if {new_target} equals {target}.
                if target == new_target {
                    Node::ReplaceInput(
                        node,
                        JSConstructNodeBase::<1004>::NewTargetIndex(),
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            bound_target_function.base.base,
                            Self::broker(this),
                        ),
                    );
                } else {
                    Node::ReplaceInput(
                        node,
                        JSConstructNodeBase::<1004>::NewTargetIndex(),
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Select(
                                Self::common(this),
                                machine_representation::kTagged,
                                branch_hint::kNone,
                                branch_semantics::kUnspecified,
                            ),
                            TFGraph::NewNode_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                                target,
                                new_target,
                            ),
                            JSGraph::ConstantNoHole_ObjectRef(
                                Self::jsgraph(this),
                                bound_target_function.base.base,
                                Self::broker(this),
                            ),
                            new_target,
                        ),
                    );
                }
                // Insert the [[BoundArguments]] for {node}.
                for i in 0..bound_arguments_length {
                    Node::InsertInput(
                        node,
                        TFGraph::zone(Self::graph(this)),
                        JSCallOrConstructNode::ArgumentIndex(i as i32),
                        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(args, i as usize),
                    );
                    arity = arity.wrapping_add(1);
                }
                // Update the JSConstruct operator on {node}.
                NodeProperties::ChangeOp(
                    node,
                    JSOperatorBuilder::Construct(
                        Self::javascript(this),
                        JSCallOrConstructNode::ArityForArgc(arity) as u32,
                        ConstructParameters::frequency(p),
                        &FeedbackSource::new(),
                    ),
                );
                // Try to further reduce the JSConstruct {node}.
                return Reducer::Changed(node).FollowedBy(Self::ReduceJSConstruct(this, node));
            }
            // TODO(bmeurer): Also support optimizing proxies here.
        }
        // If {target} is the result of a JSCreateBoundFunction operation,
        // we can just fold the construction and construct the bound target
        // function directly instead.
        if Node::opcode(target) == IrOpcode::kJSCreateBoundFunction {
            let bound_target_function = NodeProperties::GetValueInput(target, 0);
            let bound_arguments_length = (*CreateBoundFunctionParametersOf(Node::op(target))).arity() as u32;
            // Patch the {node} to use [[BoundTargetFunction]].
            Node::ReplaceInput(node, JSConstructNodeBase::<1004>::TargetIndex(), bound_target_function);
            // Patch {node} to use [[BoundTargetFunction]]
            // as new.target if {new_target} equals {target}.
            if target == new_target {
                Node::ReplaceInput(node, JSConstructNodeBase::<1004>::NewTargetIndex(), bound_target_function);
            } else {
                Node::ReplaceInput(
                    node,
                    JSConstructNodeBase::<1004>::NewTargetIndex(),
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Select(
                            Self::common(this),
                            machine_representation::kTagged,
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                            target,
                            new_target,
                        ),
                        bound_target_function,
                        new_target,
                    ),
                );
            }
            // Insert the [[BoundArguments]] for {node}.
            for i in 0..bound_arguments_length {
                let value = NodeProperties::GetValueInput(target, 2u32.wrapping_add(i) as i32);
                Node::InsertInput(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    JSCallOrConstructNode::ArgumentIndex(i as i32),
                    value,
                );
                arity = arity.wrapping_add(1);
            }
            // Update the JSConstruct operator on {node}.
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Construct(
                    Self::javascript(this),
                    JSCallOrConstructNode::ArityForArgc(arity) as u32,
                    ConstructParameters::frequency(p),
                    &FeedbackSource::new(),
                ),
            );
            // Try to further reduce the JSConstruct {node}.
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSConstruct(this, node));
        }
        Reducer::NoChange()
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.indexof
    /// https://tc39.es/ecma262/#sec-string.prototype.includes
    pub unsafe fn ReduceStringPrototypeIndexOfIncludes(
        this: *mut Self,
        node: *mut Node,
        variant: JSCallReducer_StringIndexOfIncludesVariant,
    ) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) > 0 {
            let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
            let new_receiver = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                    receiver,
                    effect,
                    control,
                ),
            );
            let search_string = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
            let new_search_string = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                    search_string,
                    effect,
                    control,
                ),
            );
            let mut new_position = GetArgumentOrZeroIfUndefined(&raw const n, 1, Self::jsgraph(this));
            if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) > 1 {
                new_position = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), CallParameters::feedback(p)),
                        new_position,
                        effect,
                        control,
                    ),
                );
                let receiver_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
                    new_receiver,
                );
                new_position = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberMin(Self::simplified(this)),
                    TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                        new_position,
                        JSGraph::ZeroConstant(Self::jsgraph(this)),
                    ),
                    receiver_length,
                );
            }
            NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
            Node::ReplaceInput(node, 0, new_receiver);
            Node::ReplaceInput(node, 1, new_search_string);
            Node::ReplaceInput(node, 2, new_position);
            Node::TrimInputCount(node, 3);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::StringIndexOf(Self::simplified(this)));
            if variant == js_call_reducer_string_index_of_includes_variant::kIndexOf {
                return Reducer::Changed(node);
            } else {
                let result = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                        node,
                        JSGraph::SmiConstant(Self::jsgraph(this), -1),
                    ),
                );
                return AdvancedReducer::Replace(result);
            }
        }
        Reducer::NoChange()
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.substring
    pub unsafe fn ReduceStringPrototypeSubstring(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceStringPrototypeSubstring(a).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.slice
    pub unsafe fn ReduceStringPrototypeSlice(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceStringPrototypeSlice(a).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.substr
    pub unsafe fn ReduceStringPrototypeSubstr(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let mut receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut start = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let mut end =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        receiver = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                receiver,
                effect,
                control,
            ),
        );
        start = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), CallParameters::feedback(p)),
                start,
                effect,
                control,
            ),
        );
        let length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            receiver,
        );
        // Replace {end} argument with {length} if it is undefined.
        let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Undefined>(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            end,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_Node_ptr();
        let vtrue = length;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_Node_ptr();
        efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), CallParameters::feedback(p)),
            end,
            efalse,
            if_false,
        );
        let vfalse = efalse;
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        end = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            vtrue,
            vfalse,
            control,
        );
        let mut initStart = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kTagged,
                branch_hint::kFalse,
                branch_semantics::kUnspecified,
            ),
            TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                start,
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            ),
            TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                    length,
                    start,
                ),
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            ),
            start,
        );
        // The select above guarantees that initStart is non-negative, but
        // our typer can't figure that out yet.
        initStart = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), Type::UnsignedSmall()),
                initStart,
                effect,
                control,
            ),
        );
        let resultLength = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberMin(Self::simplified(this)),
            TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                end,
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            ),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                length,
                initStart,
            ),
        );
        // The select below uses {resultLength} only if {resultLength > 0},
        // but our typer can't figure that out yet.
        let to = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), Type::UnsignedSmall()),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                    initStart,
                    resultLength,
                ),
                effect,
                control,
            ),
        );
        // Return empty string if {from} is smaller than {to}.
        let check = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
            JSGraph::ZeroConstant(Self::jsgraph(this)),
            resultLength,
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_Node_ptr();
        etrue = TFGraph::NewNode_Node_ptr_6ece(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringSubstring(Self::simplified(this)),
            receiver,
            initStart,
            to,
            etrue,
            if_true,
        );
        let vtrue = etrue;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_Node_ptr();
        let vfalse = JSGraph::EmptyStringConstant(Self::jsgraph(this)).to_Node_ptr();
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        let result_string = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            vtrue,
            vfalse,
            control,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            result_string,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(result_string)
    }

    pub unsafe fn ReduceJSConstructWithArrayLike(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBase::<1005>::compiler_new_Node_ptr_e9986(node);
        let p = JSConstructNodeBase::<1005>::Parameters(&raw const n);
        let arraylike_index = JSCallOrConstructNode::LastArgumentIndex(&raw const n.base);
        Self::ReduceCallOrConstructWithArrayLikeOrSpread(
            this,
            node,
            JSConstructNodeBase::<1005>::compiler_ArgumentCount_const_f58c7(&raw const n),
            arraylike_index,
            ConstructParameters::frequency(p),
            ConstructParameters::feedback(p),
            speculation_mode::kDisallowSpeculation,
            call_feedback_relation::kTarget,
            JSConstructNodeBase::<1005>::target(&raw const n).to_Node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn ReduceJSConstructWithSpread(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBase::<1006>::compiler_new_Node_ptr_e2dc7(node);
        let p = JSConstructNodeBase::<1006>::Parameters(&raw const n);
        let spread_index = JSCallOrConstructNode::LastArgumentIndex(&raw const n.base);
        Self::ReduceCallOrConstructWithArrayLikeOrSpread(
            this,
            node,
            JSConstructNodeBase::<1006>::compiler_ArgumentCount_const_b0e55(&raw const n),
            spread_index,
            ConstructParameters::frequency(p),
            ConstructParameters::feedback(p),
            speculation_mode::kDisallowSpeculation,
            call_feedback_relation::kTarget,
            JSConstructNodeBase::<1006>::target(&raw const n).to_Node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn ReduceJSConstructForwardAllArgs(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBase::<1003>::compiler_new_Node_ptr_a5509(node);
        // If this frame is not being inlined, JSConstructForwardAllArgs will be
        // lowered later in JSGenericLowering to a builtin call.
        let mut frame_state = n.base.base.frame_state();
        if Node::opcode(frame_state.outer_frame_state()) != IrOpcode::kFrameState {
            return Reducer::NoChange();
        }
        // Hook up the arguments directly when forwarding arguments of inlined frames.
        let outer_state = FrameState::new(frame_state.outer_frame_state());
        let outer_info = *outer_state.frame_state_info();
        if FrameStateInfo::type_(&raw const outer_info) == frame_state_type::kInlinedExtraArguments {
            frame_state = outer_state;
        }
        if Node::opcode(frame_state.parameters()) == IrOpcode::kDeadValue {
            return Reducer::NoChange();
        }
        let mut argc: i32 = 0;
        let parameters_access = StateValuesAccess::new(frame_state.parameters());
        let mut it = parameters_access.begin_without_receiver();
        while !StateValuesAccess_iterator::done(&raw const it) {
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                JSCallOrConstructNode::ArgumentIndex(argc),
                StateValuesAccess_iterator::node(&raw mut it),
            );
            argc = argc.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut it);
        }
        let p = JSConstructNodeBase::<1003>::Parameters(&raw const n);
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Construct(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(argc) as u32,
                ConstructParameters::frequency(p),
                ConstructParameters::feedback(p),
            ),
        );
        Self::CheckIfConstructor(this, node);
        Reducer::Changed(node).FollowedBy(Self::ReduceJSConstruct(this, node))
    }

    pub unsafe fn ReduceReturnReceiver(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            receiver,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(receiver)
    }

    pub unsafe fn ReduceForInsufficientFeedback(
        this: *mut Self,
        node: *mut Node,
        reason: DeoptimizeReason,
    ) -> Reduction {
        if base_op_and_T_T_26ac5(Self::flags(this), Self::kBailoutOnUninitialized).base_op_lnot_const_bdfd3() {
            return Reducer::NoChange();
        }
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let frame_state =
            NodeProperties::FindFrameStateBefore(node, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph));
        let deoptimize = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Deoptimize(Self::common(this), reason, &FeedbackSource::new()),
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            deoptimize,
        );
        Node::TrimInputCount(node, 0);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Dead(Self::common(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn LoadReceiverElementsKind(
        this: *mut Self,
        receiver: *mut Node,
        effect: *mut Effect,
        control: Control,
    ) -> *mut Node {
        let mut effect_node = (*effect).base.to_Node_ptr();
        effect_node = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            receiver,
            effect_node,
            control,
        );
        let receiver_map = effect_node;
        effect_node = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapBitField2()),
            receiver_map,
            effect_node,
            control,
        );
        let receiver_bit_field2 = effect_node;
        let receiver_elements_kind = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberShiftRightLogical(Self::simplified(this)),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                receiver_bit_field2,
                JSGraph::ConstantNoHole(Self::jsgraph(this), BitField_ElementsKind_2_6_u8::base_kMask_02778 as f64),
            ),
            JSGraph::ConstantNoHole(Self::jsgraph(this), base_kShift_e82a8 as f64),
        );
        Effect::op_assign(effect, effect_node);
        receiver_elements_kind
    }

    pub unsafe fn CheckIfElementsKind(
        this: *mut Self,
        receiver_elements_kind: *mut Node,
        kind: ElementsKind,
        control: *mut Node,
        if_true: *mut *mut Node,
        if_false: *mut *mut Node,
    ) {
        let is_packed_kind = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(Self::jsgraph(this), GetPackedElementsKind(kind) as f64),
        );
        let packed_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            is_packed_kind,
            control,
        );
        let if_packed = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            packed_branch,
        );
        if IsHoleyElementsKind(kind) {
            let if_not_packed = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                packed_branch,
            );
            let is_holey_kind = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                receiver_elements_kind,
                JSGraph::ConstantNoHole(Self::jsgraph(this), GetHoleyElementsKind(kind) as f64),
            );
            let holey_branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
                is_holey_kind,
                if_not_packed,
            );
            let if_holey = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                holey_branch,
            );
            let if_not_packed_not_holey = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                holey_branch,
            );
            *if_true = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_packed,
                if_holey,
            );
            *if_false = if_not_packed_not_holey;
        } else {
            *if_true = if_packed;
            *if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                packed_branch,
            );
        }
    }

    /// ES6 section 23.1.3.1 Array.prototype.at ( )
    pub unsafe fn ReduceArrayPrototypeAt(this: *mut Self, node: *mut Node) -> Reduction {
        if !(*v8_flags.p()).turbo_inline_array_builtins.to_bool() {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        // Collecting maps, and checking if a fallback builtin call will be required
        // (it is required if at least one map doesn't support fast array iteration).
        let mut maps = ZoneVector::<MapRef>::new(JSHeapBroker::zone(Self::broker(this)));
        let mut needs_fallback_builtin_call = false;
        let range_1 = MapInference::GetMaps(inference);
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
        let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            if MapRef::supports_fast_array_iteration(&raw const map, Self::broker(this)) {
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut maps, &raw const map);
            } else {
                needs_fallback_builtin_call = true;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        if ZoneVector::<MapRef>::empty(&raw const maps) {
            // No map in the feedback supports fast iteration. Keeping the builtin call.
            return Reducer::NoChange();
        }
        if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        let subgraph: TNode<Object> = {
            rt::local!(t_1, ZoneVector<MapRef>);
            ZoneVector::<MapRef>::internal_ctor_T_c54d3(t_1, &raw const maps);
            IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypeAt(a, t_1, needs_fallback_builtin_call)
        };
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    /// ES6 section 22.1.3.18 Array.prototype.push ( )
    /// Inlined even with --no-turbo-inline-array-builtins, which gates the iterating
    /// array builtins; push is hot enough to always be worth inlining.
    pub unsafe fn ReduceArrayPrototypePush(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let receiver_maps = MapInference::GetMaps(inference);
        let mut kinds = vector_JsType::new();
        let _kinds = rt::guard(&raw mut kinds);
        if !CanInlineArrayResizingBuiltin(Self::broker(this), receiver_maps, &raw mut kinds, true) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        rt::local!(a, IteratingArrayBuiltinReducerAssembler);
        IteratingArrayBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        GraphAssembler::InitializeEffectControl(
            a as *mut GraphAssembler,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        let subgraph = TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
            IteratingArrayBuiltinReducerAssembler::ReduceArrayPrototypePush(a, inference),
        );
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    /// ES6 section 22.1.3.17 Array.prototype.pop ( )
    pub unsafe fn ReduceArrayPrototypePop(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let receiver_maps = MapInference::GetMaps(inference);
        let mut kinds = vector_JsType::new();
        let _kinds = rt::guard(&raw mut kinds);
        if !CanInlineArrayResizingBuiltin(Self::broker(this), receiver_maps, &raw mut kinds, false) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let mut controls_to_merge = __Cr_vector_Node_ptr_6063a::new();
        let _controls_to_merge = rt::guard(&raw mut controls_to_merge);
        let mut effects_to_merge = __Cr_vector_Node_ptr_6063a::new();
        let _effects_to_merge = rt::guard(&raw mut effects_to_merge);
        let mut values_to_merge = __Cr_vector_Node_ptr_6063a::new();
        let _values_to_merge = rt::guard(&raw mut values_to_merge);
        let mut value = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let receiver_elements_kind = Self::LoadReceiverElementsKind(this, receiver, &raw mut effect, control);
        let mut next_control = control.base.to_Node_ptr();
        let next_effect = effect.base.to_Node_ptr();
        let mut i: usize = 0;
        while i < vector_JsType::size(&raw const kinds) {
            let kind = *vector_JsType::op_index(&raw mut kinds, i);
            Control::op_assign(&raw mut control, next_control);
            Effect::op_assign(&raw mut effect, next_effect);
            // We do not need branch for the last elements kind.
            if i != vector_JsType::size(&raw const kinds).wrapping_sub(1) {
                let mut control_node = control.base.to_Node_ptr();
                Self::CheckIfElementsKind(
                    this,
                    receiver_elements_kind,
                    kind,
                    control_node,
                    &raw mut control_node,
                    &raw mut next_control,
                );
                Control::op_assign(&raw mut control, control_node);
            }
            // Load the "length" property of the {receiver}.
            let length = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            // Check if the {receiver} has any elements.
            let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                length,
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            );
            let branch = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
                check,
                control,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            );
            let etrue = effect.base.to_Node_ptr();
            let vtrue = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            );
            let mut efalse = effect.base.to_Node_ptr();
            // TODO(turbofan): We should trim the backing store if the capacity is too
            // big, as implemented in elements.cc:ElementsAccessorBase::SetLengthImpl.

            // Load the elements backing store from the {receiver}.
            efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSObjectElements()),
                receiver,
                efalse,
                if_false,
            );
            let mut elements = efalse;
            // Ensure that we aren't popping from a copy-on-write backing store.
            if IsSmiOrObjectElementsKind(kind) {
                efalse = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::EnsureWritableFastElements(Self::simplified(this)),
                    receiver,
                    elements,
                    efalse,
                    if_false,
                );
                elements = efalse;
            }
            // Compute the new {length}.
            let mut new_length = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                length,
                JSGraph::OneConstant(Self::jsgraph(this)),
            );
            if FlagValues::turbo_typer_hardening.to_bool() {
                efalse = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kAbortOnOutOfBounds),
                    ),
                    new_length,
                    length,
                    efalse,
                    if_false,
                );
                new_length = efalse;
            }
            // Store the new {length} to the {receiver}.
            efalse = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
                    true,
                ),
                receiver,
                new_length,
                efalse,
                if_false,
            );
            // Load the last entry from the {elements}.
            efalse = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadElement(
                    Self::simplified(this),
                    &AccessBuilder::ForFixedArrayElement_ElementsKind(kind),
                ),
                elements,
                new_length,
                efalse,
                if_false,
            );
            let vfalse = efalse;
            // Store a hole to the element we just removed from the {receiver}.
            efalse = TFGraph::NewNode_Node_ptr_670f(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreElement(
                    Self::simplified(this),
                    &AccessBuilder::ForFixedArrayElement_ElementsKind(GetHoleyElementsKind(kind)),
                ),
                elements,
                new_length,
                JSGraph::TheHoleConstant(Self::jsgraph(this)),
                efalse,
                if_false,
            );
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 2),
                    if_true,
                    if_false,
                ),
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    etrue,
                    efalse,
                    control,
                ),
            );
            value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                vtrue,
                vfalse,
                control,
            );
            // Convert the hole to undefined. Do this last, so that we can optimize
            // conversion operator via some smart strength reduction in many cases.
            if IsHoleyElementsKind(kind) {
                value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ConvertTaggedHoleToUndefined(Self::simplified(this)),
                    value,
                );
            }
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut controls_to_merge, control.base.to_Node_ptr());
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut effects_to_merge, effect.base.to_Node_ptr());
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut values_to_merge, value);
            i += 1;
        }
        if __Cr_vector_Node_ptr_6063a::size(&raw const controls_to_merge) > 1 {
            let count = __Cr_vector_Node_ptr_6063a::size(&raw const controls_to_merge) as i32;
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), count),
                    count,
                    __Cr_vector_Node_ptr_6063a::front(&raw mut controls_to_merge),
                    false,
                ),
            );
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut effects_to_merge, control.base.to_Node_ptr());
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), count),
                    count.wrapping_add(1),
                    __Cr_vector_Node_ptr_6063a::front(&raw mut effects_to_merge),
                    false,
                ),
            );
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut values_to_merge, control.base.to_Node_ptr());
            value = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, count),
                count.wrapping_add(1),
                __Cr_vector_Node_ptr_6063a::front(&raw mut values_to_merge),
                false,
            );
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 22.1.3.22 Array.prototype.shift ( )
    /// Currently disabled. See https://crbug.com/v8/14409
    pub unsafe fn ReduceArrayPrototypeShift(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let receiver_maps = MapInference::GetMaps(inference);
        let mut kinds = vector_JsType::new();
        let _kinds = rt::guard(&raw mut kinds);
        if !CanInlineArrayResizingBuiltin(Self::broker(this), receiver_maps, &raw mut kinds, false) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let mut controls_to_merge = __Cr_vector_Node_ptr_6063a::new();
        let _controls_to_merge = rt::guard(&raw mut controls_to_merge);
        let mut effects_to_merge = __Cr_vector_Node_ptr_6063a::new();
        let _effects_to_merge = rt::guard(&raw mut effects_to_merge);
        let mut values_to_merge = __Cr_vector_Node_ptr_6063a::new();
        let _values_to_merge = rt::guard(&raw mut values_to_merge);
        let mut value = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let receiver_elements_kind = Self::LoadReceiverElementsKind(this, receiver, &raw mut effect, control);
        let mut next_control = control.base.to_Node_ptr();
        let next_effect = effect.base.to_Node_ptr();
        let mut i: usize = 0;
        while i < vector_JsType::size(&raw const kinds) {
            let kind = *vector_JsType::op_index(&raw mut kinds, i);
            Control::op_assign(&raw mut control, next_control);
            Effect::op_assign(&raw mut effect, next_effect);
            // We do not need branch for the last elements kind.
            if i != vector_JsType::size(&raw const kinds).wrapping_sub(1) {
                let mut control_node = control.base.to_Node_ptr();
                Self::CheckIfElementsKind(
                    this,
                    receiver_elements_kind,
                    kind,
                    control_node,
                    &raw mut control_node,
                    &raw mut next_control,
                );
                Control::op_assign(&raw mut control, control_node);
            }
            // Load length of the {receiver}.
            let length = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            // Return undefined if {receiver} has no elements.
            let check0 = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                length,
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            );
            let branch0 = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
                check0,
                control,
            );
            let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch0,
            );
            let etrue0 = effect.base.to_Node_ptr();
            let vtrue0 = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            let mut if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch0,
            );
            let mut efalse0 = effect.base.to_Node_ptr();
            // Check if we should take the fast-path.
            let check1 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this)),
                length,
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSArray::kMaxCopyElements as f64),
            );
            let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
                check1,
                if_false0,
            );
            let mut if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch1,
            );
            let mut etrue1 = efalse0;
            etrue1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSObjectElements()),
                receiver,
                etrue1,
                if_true1,
            );
            let mut elements = etrue1;
            // Load the first element here, which we return below.
            etrue1 =
                TFGraph::NewNode_Operator_ptr_Node_ptr_T_Node_ptr_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadElement(
                        Self::simplified(this),
                        &AccessBuilder::ForFixedArrayElement_ElementsKind(kind),
                    ),
                    elements,
                    JSGraph::ZeroConstant(Self::jsgraph(this)),
                    etrue1,
                    if_true1,
                );
            let vtrue1 = etrue1;
            // Ensure that we aren't shifting a copy-on-write backing store.
            if IsSmiOrObjectElementsKind(kind) {
                etrue1 = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::EnsureWritableFastElements(Self::simplified(this)),
                    receiver,
                    elements,
                    etrue1,
                    if_true1,
                );
                elements = etrue1;
            }
            // Shift the remaining {elements} by one towards the start.
            let loop_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                if_true1,
                if_true1,
            );
            let eloop = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue1,
                etrue1,
                loop_,
            );
            let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Terminate(Self::common(this)),
                eloop,
                loop_,
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                terminate,
            );
            let index = TFGraph::NewNode_Operator_ptr_T_Node_ptr_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                JSGraph::OneConstant(Self::jsgraph(this)),
                JSGraph::ConstantNoHole(Self::jsgraph(this), (JSArray::kMaxCopyElements - 1) as f64),
                loop_,
            );
            let check2 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                index,
                length,
            );
            let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
                check2,
                loop_,
            );
            if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch2,
            );
            etrue1 = eloop;
            let control2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch2,
            );
            let mut effect2 = etrue1;
            let access = AccessBuilder::ForFixedArrayElement_ElementsKind(kind);
            // When disable v8_flags.turbo_loop_variable, typer cannot infer index
            // is in [1, kMaxCopyElements-1], and will break in representing
            // kRepFloat64 (Range(1, inf)) to kRepWord64 when converting
            // input for kLoadElement. So we need to add type guard here.
            // And we need to use index when using NumberLessThan to check
            // terminate and updating index, otherwise which will break inducing
            // variables in LoopVariableOptimizer.
            const { assert!(JSArray::kMaxCopyElements < kSmiMaxValue) };
            effect2 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), Type::UnsignedSmall()),
                index,
                effect2,
                control2,
            );
            let index_retyped = effect2;
            effect2 = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), &raw const access),
                elements,
                index_retyped,
                effect2,
                control2,
            );
            let value2 = effect2;
            effect2 = TFGraph::NewNode_Node_ptr_6ece(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreElement(Self::simplified(this), &raw const access),
                elements,
                TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                    index_retyped,
                    JSGraph::OneConstant(Self::jsgraph(this)),
                ),
                value2,
                effect2,
                control2,
            );
            Node::ReplaceInput(loop_, 1, control2);
            Node::ReplaceInput(eloop, 1, effect2);
            Node::ReplaceInput(
                index,
                1,
                TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                    index,
                    JSGraph::OneConstant(Self::jsgraph(this)),
                ),
            );
            // Compute the new {length}.
            let mut new_length = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                length,
                JSGraph::OneConstant(Self::jsgraph(this)),
            );
            if FlagValues::turbo_typer_hardening.to_bool() {
                etrue1 = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kAbortOnOutOfBounds),
                    ),
                    new_length,
                    length,
                    etrue1,
                    if_true1,
                );
                new_length = etrue1;
            }
            // Store the new {length} to the {receiver}.
            etrue1 = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSArrayLength_ElementsKind(kind),
                    true,
                ),
                receiver,
                new_length,
                etrue1,
                if_true1,
            );
            // Store a hole to the element we just removed from the {receiver}.
            etrue1 = TFGraph::NewNode_Node_ptr_670f(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreElement(
                    Self::simplified(this),
                    &AccessBuilder::ForFixedArrayElement_ElementsKind(GetHoleyElementsKind(kind)),
                ),
                elements,
                new_length,
                JSGraph::TheHoleConstant(Self::jsgraph(this)),
                etrue1,
                if_true1,
            );
            let mut if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch1,
            );
            let mut efalse1 = efalse0;
            // Call the generic C++ implementation.
            let builtin = builtin::ArrayShift;
            let call_descriptor = Linkage::GetCPPBuiltinCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                BuiltinArguments::kNumExtraArgsWithReceiver,
                Builtins::name(builtin),
                Operator::properties(Node::op(node)),
                <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            );
            let has_builtin_exit_frame = true;
            let stub_code =
                JSGraph::CEntryStubConstant(Self::jsgraph(this), 1, argv_mode::kStack, has_builtin_exit_frame);
            let builtin_entry = Builtins::CppEntryOf(builtin);
            let entry = MachineGraph::ExternalConstant_ExternalReference(
                Self::jsgraph(this) as *mut MachineGraph,
                ExternalReference::Create_usize(builtin_entry, ExternalReference::BUILTIN_CALL),
            );
            let argc = JSGraph::ConstantNoHole(Self::jsgraph(this), BuiltinArguments::kNumExtraArgsWithReceiver as f64);
            const { assert!(BuiltinArguments::kNewTargetIndex == 0) };
            const { assert!(BuiltinArguments::kTargetIndex == 1) };
            // No padding required.
            const { assert!(BuiltinArguments::kNumExtraArgs == 3) };
            // Extra CPP builtin arguments.
            // JS arguments.
            // CEntry arguments.
            let vfalse1 = TFGraph::NewNode_Node_ptr_99f7(
                Self::graph(this),
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                stub_code,
                /* new.target */ JSGraph::UndefinedConstant(Self::jsgraph(this)),
                /* target */ target,
                /* argc */ argc,
                receiver,
                entry,
                argc,
                context,
                frame_state,
                efalse1,
                if_false1,
            );
            efalse1 = vfalse1;
            if_false1 = efalse1;
            if_false0 = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true1,
                if_false1,
            );
            efalse0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue1,
                efalse1,
                if_false0,
            );
            let vfalse0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                vtrue1,
                vfalse1,
                if_false0,
            );
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 2),
                    if_true0,
                    if_false0,
                ),
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    etrue0,
                    efalse0,
                    control,
                ),
            );
            value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                vtrue0,
                vfalse0,
                control,
            );
            // Convert the hole to undefined. Do this last, so that we can optimize
            // conversion operator via some smart strength reduction in many cases.
            if IsHoleyElementsKind(kind) {
                value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ConvertTaggedHoleToUndefined(Self::simplified(this)),
                    value,
                );
            }
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut controls_to_merge, control.base.to_Node_ptr());
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut effects_to_merge, effect.base.to_Node_ptr());
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut values_to_merge, value);
            i += 1;
        }
        if __Cr_vector_Node_ptr_6063a::size(&raw const controls_to_merge) > 1 {
            let count = __Cr_vector_Node_ptr_6063a::size(&raw const controls_to_merge) as i32;
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), count),
                    count,
                    __Cr_vector_Node_ptr_6063a::front(&raw mut controls_to_merge),
                    false,
                ),
            );
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut effects_to_merge, control.base.to_Node_ptr());
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), count),
                    count.wrapping_add(1),
                    __Cr_vector_Node_ptr_6063a::front(&raw mut effects_to_merge),
                    false,
                ),
            );
            __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_780bf(&raw mut values_to_merge, control.base.to_Node_ptr());
            value = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, count),
                count.wrapping_add(1),
                __Cr_vector_Node_ptr_6063a::front(&raw mut values_to_merge),
                false,
            );
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 22.1.3.23 Array.prototype.slice ( )
    pub unsafe fn ReduceArrayPrototypeSlice(this: *mut Self, node: *mut Node) -> Reduction {
        if !(*v8_flags.p()).turbo_inline_array_builtins.to_bool() {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let start = JSCallOrConstructNode::ArgumentOr(
            &raw const n.base,
            0,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraph::ZeroConstant(Self::jsgraph(this))),
        )
        .to_Node_ptr();
        let end = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Optimize for the case where we simply clone the {receiver}, i.e. when the
        // {start} is zero and the {end} is undefined (meaning it will be set to
        // {receiver}s "length" property).

        // This logic should be in sync with ArrayPrototypeSlice (to a reasonable
        // degree). This is because CloneFastJSArray produces arrays which are
        // potentially COW. If there's a discrepancy, TF generates code which produces
        // a COW array and then expects it to be non-COW (or the other way around) ->
        // immediate deopt.

        // LINT.IfChange(ArrayPrototypeSlice)
        if !FloatMatcher::<f64, 23>::Is_f64_ref(&FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(start), &0.0)
            || !HeapObjectMatcher::Is(
                &HeapObjectMatcher::new(end),
                &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            )
        {
            return Reducer::NoChange();
        }
        // LINT.ThenChange(/src/builtins/array-slice.tq:ArrayPrototypeSlice)

        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let receiver_maps = MapInference::GetMaps(inference);
        // Check that the maps are of JSArray (and more).
        // TODO(turbofan): Consider adding special case for the common pattern
        // `slice.call(arguments)`, for example jQuery makes heavy use of that.
        let mut can_be_holey = false;
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(receiver_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(receiver_maps);
        while begin_1.op_ne(end_1) {
            let receiver_map = begin_1.op_deref();
            if !MapRef::supports_fast_array_iteration(&raw const receiver_map, Self::broker(this)) {
                return MapInference::NoChange(inference);
            }
            if IsHoleyElementsKind(MapRef::elements_kind(&raw const receiver_map)) {
                can_be_holey = true;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        if !CompilationDependencies::DependOnArraySpeciesProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        if can_be_holey && !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // TODO(turbofan): We can do even better here, either adding a CloneArray
        // simplified operator, whose output type indicates that it's an Array,
        // saving subsequent checks, or yet better, by introducing new operators
        // CopySmiOrObjectElements / CopyDoubleElements and inlining the JSArray
        // allocation in here. That way we'd even get escape analysis and scalar
        // replacement to help in some cases.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::CloneFastJSArray);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            op_or(Operator::kNoThrow, Operator::kNoDeopt),
            stub_call_mode::kCallCodeObject,
        );
        // Calls to Builtin::kCloneFastJSArray produce COW arrays
        // if the original array is COW
        let clone = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_8bc6(
                Self::graph(this),
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
                receiver,
                context,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            clone,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(clone)
    }

    /// ES6 section 22.1.2.2 Array.isArray ( arg )
    pub unsafe fn ReduceArrayIsArray(this: *mut Self, node: *mut Node) -> Reduction {
        // We certainly know that undefined is not an array.
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let object = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        Node::ReplaceInput(node, 0, object);
        Node::ReplaceInput(node, 1, context);
        Node::ReplaceInput(node, 2, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 3, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 5);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ObjectIsArray(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceArrayIterator(
        this: *mut Self,
        node: *mut Node,
        array_kind: JSCallReducer_ArrayIteratorKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // Check if we know that {receiver} is a valid JSReceiver.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAreJSReceiver(inference) {
            return Reducer::NoChange();
        }
        // TypedArray iteration is stricter: it throws if the receiver is not a typed
        // array. So don't bother optimizing in that case.
        if array_kind == js_call_reducer_array_iterator_kind::kTypedArray
            && !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return Reducer::NoChange();
        }
        if array_kind == js_call_reducer_array_iterator_kind::kTypedArray {
            // Make sure we deopt when the JSArrayBuffer is detached.
            if !CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this)) {
                let p = CallParametersOf(Node::op(node));
                if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
                    return Reducer::NoChange();
                }
                rt::local!(elements_kinds, set_u8);
                set_u8::ctor(elements_kinds);
                let _elements_kinds = rt::guard(elements_kinds);
                let range_1 = MapInference::GetMaps(inference);
                let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
                let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
                while begin_1.op_ne(end_1) {
                    let map = begin_1.op_deref();
                    set_u8::__Cr_insert_ElementsKind_ref_be360(
                        elements_kinds,
                        &mut MapRef::elements_kind(&raw const map),
                    );
                    ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
                }
                // The following detach check is built with the given {elements_kinds} in
                // mind, so we have to install dependency on those.
                MapInference::RelyOnMapsPreferStability(
                    inference,
                    Self::dependencies(this),
                    Self::jsgraph(this),
                    &raw mut effect,
                    control,
                    CallParameters::feedback(CallParametersOf(Node::op(node))),
                );
                rt::local!(a, JSCallReducerAssembler);
                JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
                let _a = rt::guard(a);
                {
                    rt::temp!(t_1, set_u8);
                    JSGraphAssembler::CheckIfTypedArrayWasDetachedOrOutOfBounds(
                        a as *mut JSGraphAssembler,
                        TNode::<JSTypedArray>::UncheckedCast(receiver),
                        {
                            set_u8::ctor_T(t_1.p(), elements_kinds);
                            t_1.live()
                        },
                        CallParameters::feedback(p),
                    );
                }
                let mut t_3 = Self::ReleaseEffectAndControlFromAssembler(this, a);
                tuple_Effect_ref_Control_ref::op_assign_Node_ptr_Node_ptr_0(
                    &mut tie_Effect_Control(&raw mut effect, &raw mut control),
                    &raw mut t_3,
                );
            }
        }
        // JSCreateArrayIterator doesn't have control output, so we bypass the old
        // JSCall node on the control chain.
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, node, control.base.to_Node_ptr());
        // Morph the {node} into a JSCreateArrayIterator with the given {kind}.
        Node::ReplaceInput(node, 0, receiver);
        Node::ReplaceInput(node, 1, context);
        Node::ReplaceInput(node, 2, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 3, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 4);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::CreateArrayIterator(Self::javascript(this), iteration_kind));
        Reducer::Changed(node)
    }

    /// https://tc39.es/ecma262/#sec-generator.prototype.next
    pub unsafe fn ReduceGeneratorPrototypeNext(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let value = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        // We build a LAZY_WITH_CATCH continuation frame state for the inlined call
        // so the deoptimizer treats the lazy-deopt continuation as a catch handler
        // when a throw arrives at the inlined call PC after the optimized code is
        // invalidated. That requires the surrounding function's SharedFunctionInfo,
        // which lives in the outer frame state.
        let outer_frame_state = n.base.base.frame_state();
        let mut outer_shared = Handle::<SharedFunctionInfo>::new();
        if !FrameStateInfo::shared_info(outer_frame_state.frame_state_info())
            .internal_ToHandle_T_const_64_1503d(&raw mut outer_shared)
        {
            return Reducer::NoChange();
        }
        // Don't inline Generator.prototype.next across native contexts.
        let m = HeapObjectMatcher::new(JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr());
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            && ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            if !ObjectRef::equals(
                &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                Self::native_context(this).base.base.base,
            ) {
                return Reducer::NoChange();
            }
        }
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        let mut can_use_static_maps = false;
        if MapInference::HaveMaps(inference)
            && MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_GENERATOR_OBJECT_TYPE)
        {
            can_use_static_maps = true;
            let range_1 = MapInference::GetMaps(inference);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let map = begin_1.op_deref();
                let ctor = MapRef::GetConstructor(&raw const map, Self::broker(this));
                if !ctor.has_value()
                    || !ObjectRef::IsJSFunction(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut ctor.compiler_op_arrow_const_e4f7d(),
                    ))
                    || !ObjectRef::equals(
                        &JSFunctionRef::native_context(
                            &ObjectRef::AsJSFunction(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                                &mut ctor.compiler_op_arrow_const_e4f7d(),
                            )),
                            Self::broker(this),
                        )
                        .base
                        .base
                        .base,
                        Self::native_context(this).base.base.base,
                    )
                {
                    return MapInference::NoChange(inference);
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
        }
        if can_use_static_maps {
            MapInference::RelyOnMapsPreferStability(
                inference,
                Self::dependencies(this),
                Self::jsgraph(this),
                &raw mut effect,
                control,
                CallParameters::feedback(p),
            );
        } else {
            // If we have no reliable map feedback (e.g. megamorphic next() calls),
            // we can still inline the generator resume by emitting a dynamic
            // instance type check, and deoptimizing if it's not a generator.

            // 1. Check if receiver is a Smi.
            let is_smi = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
                receiver,
            );
            let is_not_smi = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                is_smi,
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kSmi,
                        CallParameters::feedback(p),
                    ),
                    is_not_smi,
                    effect,
                    control,
                ),
            );
            // 2. Check if receiver's InstanceType is JS_GENERATOR_OBJECT_TYPE.
            let receiver_map = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            let receiver_instance_type = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapInstanceType()),
                    receiver_map,
                    effect,
                    control,
                ),
            );
            let is_generator = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                receiver_instance_type,
                JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::JS_GENERATOR_OBJECT_TYPE as f64),
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kWrongInstanceType,
                        CallParameters::feedback(p),
                    ),
                    is_generator,
                    effect,
                    control,
                ),
            );
            let receiver_context = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSGeneratorObjectContext(),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            let receiver_context_map = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                    ),
                    receiver_context,
                    effect,
                    control,
                ),
            );
            let receiver_native_context = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapNativeContext()),
                    receiver_context_map,
                    effect,
                    control,
                ),
            );
            let target_native_context = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                Self::native_context(this).base.base.base,
                Self::broker(this),
            );
            let check_realm = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                receiver_native_context,
                target_native_context,
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kWrongValue,
                        CallParameters::feedback(p),
                    ),
                    check_realm,
                    effect,
                    control,
                ),
            );
        }
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSGeneratorObjectContinuation(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let closed = JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kGeneratorClosed as f64);
        let check_closed = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_continuation,
            closed,
        );
        let branch_closed = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check_closed,
            control,
        );
        let if_receiverisclosed = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch_closed,
        );
        let mut if_receiverisrunning = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch_closed,
        );
        // If closed: return {value: undefined, done: true}
        let mut e_receiverisclosed = effect.base.to_Node_ptr();
        e_receiverisclosed = TFGraph::NewNode_TNode_Undefined_8c7b(
            Self::graph(this),
            JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
            JSGraph::TrueConstant(Self::jsgraph(this)),
            context,
            e_receiverisclosed,
        );
        let v_receiverisclosed = e_receiverisclosed;
        // If not closed, check if executing.
        let executing = JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting as f64);
        let check_executing = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_continuation,
            executing,
        );
        // A throwing/deopting check is better here, since executing generators are
        // extremely rare. We can just deoptimize if it's executing.
        let mut e_receiverisrunning = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckIf(
                Self::simplified(this),
                deoptimize_reason::kWrongCallTarget,
                CallParameters::feedback(p),
            ),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                check_executing,
            ),
            effect,
            if_receiverisrunning,
        );
        // Set resume_mode to kNext.
        e_receiverisrunning = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSGeneratorObjectResumeMode(),
                true,
            ),
            receiver,
            JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kNext as f64),
            e_receiverisrunning,
            if_receiverisrunning,
        );
        // Emit Call to ResumeGeneratorTrampoline
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ResumeGeneratorTrampoline);
        let descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        );
        // Use a GeneratorPrototypeNextLazyDeoptContinuation to wrap the yielded
        // value correctly in case of a lazy deopt. LAZY_WITH_CATCH so the
        // continuation also handles the deopt-on-throw case (close the generator
        // and rethrow); see frame_state setup above.
        let mut lazy_deopt_parameters: [*mut Node; 2] = [
            /* receiver of the JS continuation */ JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            /* generator argument */ receiver,
        ];
        let frame_state = CreateJavaScriptBuiltinContinuationFrameState(
            Self::jsgraph(this),
            MakeRef_SharedFunctionInfo(Self::broker(this), outer_shared),
            builtin::GeneratorPrototypeNextLazyDeoptContinuation,
            JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr(),
            context,
            &raw mut lazy_deopt_parameters as *const *mut Node,
            rt::len(&raw const lazy_deopt_parameters) as i32,
            n.base.base.frame_state().base.base.to_Node_ptr(),
            continuation_frame_state_mode::LAZY_WITH_CATCH,
        )
        .base
        .base
        .to_Node_ptr();
        if_receiverisrunning = TFGraph::NewNode_Node_ptr_c434(
            Self::graph(this),
            CommonOperatorBuilder::Call(Self::common(this), descriptor),
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code())),
            value,
            receiver,
            context,
            frame_state,
            e_receiverisrunning,
            if_receiverisrunning,
        );
        e_receiverisrunning = if_receiverisrunning;
        let result = e_receiverisrunning;
        // Close the generator if there was an exception, then dispatch to the
        // surrounding handler (if any) or physically rethrow. The
        // LAZY_WITH_CATCH continuation above handles the same flow when the
        // optimized code is invalidated mid-call.
        let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::IfException(Self::common(this)),
            e_receiverisrunning,
            if_receiverisrunning,
        );
        let mut e_exception = if_exception;
        if_receiverisrunning = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfSuccess(Self::common(this)),
            if_receiverisrunning,
        );
        e_exception = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSGeneratorObjectContinuation(),
                true,
            ),
            receiver,
            closed,
            e_exception,
            if_exception,
        );
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            // Replace the original exception handler with our new exception path.
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                on_exception,
                if_exception,
                e_exception,
                if_exception,
            );
        } else {
            // We must physically rethrow the exception.
            e_exception = TFGraph::NewNode_Node_ptr_9eff(
                Self::graph(this),
                JSOperatorBuilder::CallRuntime_usize(
                    Self::javascript(this),
                    Runtime::kReThrow,
                    1,
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                ),
                if_exception,
                context,
                n.base.base.frame_state(),
                e_exception,
                if_exception,
            );
            let rethrow = e_exception;
            let throw_node = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Throw(Self::common(this)),
                rethrow,
                rethrow,
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                throw_node,
            );
        }
        // The generator could have returned or yielded. JSResumeGenerator returns the
        // yielded value. Check the generator's state again to see if it's executing
        // (meaning it naturally returned).
        e_receiverisrunning = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForJSGeneratorObjectContinuation(),
            ),
            receiver,
            e_receiverisrunning,
            if_receiverisrunning,
        );
        let result_continuation = e_receiverisrunning;
        let check_returned = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            result_continuation,
            executing,
        );
        let branch_returned = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check_returned,
            if_receiverisrunning,
        );
        let if_final_return = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch_returned,
        );
        let if_yielded = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch_returned,
        );
        // If it returned, close it.
        let mut e_final_return = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSGeneratorObjectContinuation(),
                true,
            ),
            receiver,
            closed,
            e_receiverisrunning,
            if_final_return,
        );
        // Wrap the returned value in an IterResult object: {value: result, done:
        // true}
        e_final_return = TFGraph::NewNode_Operator_ptr_Node_ptr_T_Node_ptr_Node_ptr_70::<True>(
            Self::graph(this),
            JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
            result,
            JSGraph::TrueConstant(Self::jsgraph(this)),
            context,
            e_final_return,
        );
        let v_final_return = e_final_return;
        // If it yielded, the value is already wrapped by the generator.
        let v_yielded = result;
        let e_yielded = e_receiverisrunning;
        // Merge the returned and yielded paths.
        let control_after_resume = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_final_return,
            if_yielded,
        );
        let e_after_resume = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            e_final_return,
            e_yielded,
            control_after_resume,
        );
        let v_after_resume = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            v_final_return,
            v_yielded,
            control_after_resume,
        );
        // Merge the originally closed path and the running path.
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_receiverisclosed,
                control_after_resume,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                e_receiverisclosed,
                e_after_resume,
                control,
            ),
        );
        let final_value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            v_receiverisclosed,
            v_after_resume,
            control,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            final_value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(final_value)
    }

    /// https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
    pub unsafe fn ReduceArrayIteratorPrototypeNext(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let iterator = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if Node::opcode(iterator) != IrOpcode::kJSCreateArrayIterator {
            return Reducer::NoChange();
        }
        let iteration_kind = (*CreateArrayIteratorParametersOf(Node::op(iterator))).kind();
        let iterated_object = NodeProperties::GetValueInput(iterator, 0);
        let iterator_effect = Effect::new(NodeProperties::GetEffectInput(iterator, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), iterated_object, iterator_effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let iterated_object_maps = MapInference::GetMaps(inference);
        // Check that various {iterated_object_maps} have compatible elements kinds.
        let mut elements_kind = MapRef::elements_kind(&(*iterated_object_maps).op_index(0));
        if IsTypedArrayElementsKind(elements_kind) {
            // TurboFan doesn't support loading from BigInt typed arrays yet.
            if elements_kind == BIGUINT64_ELEMENTS || elements_kind == BIGINT64_ELEMENTS {
                return MapInference::NoChange(inference);
            }
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(iterated_object_maps);
            let end_1 = ZoneCompactSet::<MapRef>::end(iterated_object_maps);
            while begin_1.op_ne(end_1) {
                let iterated_object_map = begin_1.op_deref();
                if MapRef::instance_type(&raw const iterated_object_map) == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE
                {
                    return MapInference::NoChange(inference);
                }
                if MapRef::elements_kind(&raw const iterated_object_map) != elements_kind {
                    return MapInference::NoChange(inference);
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
        } else if !CanInlineArrayIteratingBuiltin(Self::broker(this), iterated_object_maps, &raw mut elements_kind) {
            return MapInference::NoChange(inference);
        }
        if IsHoleyElementsKind(elements_kind)
            && !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this))
        {
            return MapInference::NoChange(inference);
        }
        // Since the map inference was done relative to {iterator_effect} rather than
        // {effect}, we need to guard the use of the map(s) even when the inference
        // was reliable.
        MapInference::InsertMapChecks(
            inference,
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        if IsTypedArrayElementsKind(elements_kind) {
            // See if we can skip the detaching check.
            if !CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this)) {
                // Bail out if the {iterated_object}s JSArrayBuffer was detached.
                let buffer = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForJSArrayBufferViewBuffer(),
                        ),
                        iterated_object,
                        effect,
                        control,
                    ),
                );
                let buffer_bit_field = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(
                            Self::simplified(this),
                            &AccessBuilder::ForJSArrayBufferBitField(),
                        ),
                        buffer,
                        effect,
                        control,
                    ),
                );
                let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                        buffer_bit_field,
                        JSGraph::ConstantNoHole(Self::jsgraph(this), BitField_bool_2_1::base_kMask_79836 as f64),
                    ),
                    JSGraph::ZeroConstant(Self::jsgraph(this)),
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckIf(
                            Self::simplified(this),
                            deoptimize_reason::kArrayBufferWasDetached,
                            CallParameters::feedback(p),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
            }
        }
        // Load the [[NextIndex]] from the {iterator} and leverage the fact
        // that we definitely know that it's in Unsigned32 range since the
        // {iterated_object} is either a JSArray or a JSTypedArray. For the
        // latter case we even know that it's a Smi in UnsignedSmall range.
        let mut index_access = AccessBuilder::ForJSArrayIteratorNextIndex();
        if !IsTypedArrayElementsKind(elements_kind) {
            index_access.type_ = (*TypeCache::Get()).kJSArrayLengthType;
        }
        let mut index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const index_access),
                iterator,
                effect,
                control,
            ),
        );
        // Load the elements of the {iterated_object}. While it feels
        // counter-intuitive to place the elements pointer load before
        // the condition below, as it might not be needed (if the {index}
        // is out of bounds for the {iterated_object}), it's better this
        // way as it allows the LoadElimination to eliminate redundant
        // reloads of the elements pointer.
        let elements = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSObjectElements()),
                iterated_object,
                effect,
                control,
            ),
        );
        // Load the length of the {iterated_object}. Due to the map checks we
        // already know something about the length here, which we can leverage
        // to generate Word32 operations below without additional checking.
        let length: *mut Node = if IsTypedArrayElementsKind(elements_kind) {
            let byte_length = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSTypedArrayByteLength(),
                    ),
                    iterated_object,
                    effect,
                    control,
                ),
            );
            let byte_length_shifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordShr(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)),
                byte_length,
                MachineGraph::UintPtrConstant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    ElementsKindToShiftSize(elements_kind) as usize,
                ),
            );
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::ExitMachineGraph(
                    Self::common(this),
                    MachineType::PointerRepresentation(),
                    (*TypeCache::Get()).kJSTypedArrayLengthType,
                ),
                byte_length_shifted,
            )
        } else {
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayLength_ElementsKind(elements_kind),
                    ),
                    iterated_object,
                    effect,
                    control,
                ),
            )
        };
        // Check whether {index} is within the valid range for the {iterated_object}.
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
            index,
            length,
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        let mut etrue = effect.base.to_Node_ptr();
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        // This extra check exists to refine the type of {index} but also to break
        // an exploitation technique that abuses typer mismatches.
        if FlagValues::turbo_typer_hardening.to_bool() {
            etrue = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckBounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    op_or_CheckBoundsFlag(
                        check_bounds_flag::kAbortOnOutOfBounds,
                        if IsTypedArrayElementsKind(elements_kind) { check_bounds_flag::kAllow64BitBounds } else { 0 },
                    ),
                ),
                index,
                length,
                etrue,
                if_true,
            );
            index = etrue;
        }
        let done_true = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        let mut value_true: *mut Node;
        if iteration_kind == iteration_kind::kKeys {
            // Just return the {index}.
            value_true = index;
        } else {
            if IsTypedArrayElementsKind(elements_kind) {
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSTypedArrayBasePointer(),
                    ),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let base_ptr = etrue;
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSTypedArrayExternalPointer(),
                    ),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let external_ptr = etrue;
                let array_type: ExternalArrayType = match elements_kind {
                    UINT8_ELEMENTS => kExternalUint8Array,
                    INT8_ELEMENTS => kExternalInt8Array,
                    UINT16_ELEMENTS => kExternalUint16Array,
                    INT16_ELEMENTS => kExternalInt16Array,
                    UINT32_ELEMENTS => kExternalUint32Array,
                    INT32_ELEMENTS => kExternalInt32Array,
                    BIGUINT64_ELEMENTS => kExternalBigUint64Array,
                    BIGINT64_ELEMENTS => kExternalBigInt64Array,
                    UINT8_CLAMPED_ELEMENTS => kExternalUint8ClampedArray,
                    FLOAT32_ELEMENTS => kExternalFloat32Array,
                    FLOAT64_ELEMENTS => kExternalFloat64Array,
                    FLOAT16_ELEMENTS => kExternalFloat16Array,
                    _ => rt::fatal!(V8_Fatal, c"unreachable code"),
                };
                etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayBufferViewBuffer(),
                    ),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let buffer = etrue;
                etrue = TFGraph::NewNode_Node_ptr_8d33(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadTypedElement(Self::simplified(this), &raw const array_type),
                    buffer,
                    base_ptr,
                    external_ptr,
                    index,
                    etrue,
                    if_true,
                );
                value_true = etrue;
            } else {
                etrue = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadElement(
                        Self::simplified(this),
                        &AccessBuilder::ForFixedArrayElement_ElementsKind(elements_kind),
                    ),
                    elements,
                    index,
                    etrue,
                    if_true,
                );
                value_true = etrue;
                // Convert hole to undefined if needed.
                if IsHoleyElementsKind(elements_kind) {
                    value_true = Self::ConvertHoleToUndefined(this, value_true, elements_kind);
                }
            }
            if iteration_kind == iteration_kind::kEntries {
                // Allocate elements for key/value pair
                etrue = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    JSOperatorBuilder::CreateKeyValueArray(Self::javascript(this)),
                    index,
                    value_true,
                    context,
                    etrue,
                );
                value_true = etrue;
            }
        }
        // Increment the [[NextIndex]] field in the {iterator}. The TypeGuards
        // above guarantee that the {next_index} is in the UnsignedSmall range.
        let next_index = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            index,
            JSGraph::OneConstant(Self::jsgraph(this)),
        );
        etrue = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const index_access, true),
            iterator,
            next_index,
            etrue,
            if_true,
        );
        let mut efalse = effect.base.to_Node_ptr();
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        // iterator.[[NextIndex]] >= array.length, stop iterating.
        let done_false = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
        let value_false = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        // Mark the {iterator} as exhausted by setting the [[NextIndex]] to a
        // value that will never pass the length check again (aka the maximum
        // value possible for the specific iterated object). Note that this is
        // different from what the specification says, which is changing the
        // [[IteratedObject]] field to undefined, but that makes it difficult
        // to eliminate the map checks and "length" accesses in for..of loops.
        let end_index = JSGraph::ConstantNoHole(Self::jsgraph(this), Type::Max(&raw const index_access.type_));
        efalse = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), &raw const index_access, true),
            iterator,
            end_index,
            efalse,
            if_false,
        );
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        let mut value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            value_true,
            value_false,
            control,
        );
        let done = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            done_true,
            done_false,
            control,
        );
        // Create IteratorResult object.
        value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_c514(
                Self::graph(this),
                JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
                value,
                done,
                context,
                effect,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 21.1.3.2 String.prototype.charCodeAt ( pos )
    pub unsafe fn ReduceStringPrototypeStringCharCodeAt(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation
            && CallParameters::speculation_mode(p) != speculation_mode::kDisallowBoundsCheckSpeculation
        {
            return Reducer::NoChange();
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceStringPrototypeCharCodeAt(a, CallParameters::speculation_mode(p))
            .to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    /// ES6 section 21.1.3.3 String.prototype.codePointAt ( pos )
    pub unsafe fn ReduceStringPrototypeStringCodePointAt(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut index = GetArgumentOrZeroIfUndefined(&raw const n, 0, Self::jsgraph(this));
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Ensure that the {receiver} is actually a String.
        receiver = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                receiver,
                effect,
                control,
            ),
        );
        // Determine the {receiver} length.
        let receiver_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            receiver,
        );
        // TODO(olivf): Support SpeculationMode::kOutOfBands.
        // Check that the {index} is within range.
        index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckBounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    <Flags<u8>>::base_new_c7c33(),
                ),
                index,
                receiver_length,
                effect,
                control,
            ),
        );
        // Return the character from the {receiver} as single character string.
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringCodePointAt(Self::simplified(this)),
                receiver,
                index,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES section 21.1.3.20
    /// String.prototype.startsWith ( searchString [ , position ] )
    pub unsafe fn ReduceStringPrototypeStartsWith(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let search_element = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this));
        // Here are three conditions:
        // First, If search_element is definitely not a string, we make no change.
        // Second, If search_element is definitely a string and its length is less
        // or equal than max inline matching sequence threshold, we could inline
        // the entire matching sequence.
        // Third, we try to inline, and have a runtime deopt if search_element is
        // not a string.
        let search_element_matcher = HeapObjectMatcher::new(search_element.to_Node_ptr());
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
            &raw const search_element_matcher.base,
        ) {
            let target_ref = HeapObjectMatcher::Ref(&raw const search_element_matcher, Self::broker(this)).base;
            if !ObjectRef::IsString(&raw const target_ref) {
                return Reducer::NoChange();
            }
            let search_element_string = ObjectRef::AsString(&raw const target_ref);
            if !StringRef::IsContentAccessible(&raw const search_element_string) {
                return Reducer::NoChange();
            }
            let length = StringRef::length(&raw const search_element_string) as i32;
            // If search_element's length is less or equal than
            // kMaxInlineMatchSequence, we inline the entire
            // matching sequence.
            if length <= Self::kMaxInlineMatchSequence {
                rt::local!(a, JSCallReducerAssembler);
                JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
                let _a = rt::guard(a);
                let subgraph =
                    JSCallReducerAssembler::ReduceStringPrototypeStartsWith_StringRef(a, search_element_string)
                        .to_Node_ptr();
                return Self::ReplaceWithSubgraph(this, a, subgraph);
            }
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a_2 = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceStringPrototypeStartsWith(a).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    /// ES section 21.1.3.7
    /// String.prototype.endsWith(searchString [, endPosition])
    pub unsafe fn ReduceStringPrototypeEndsWith(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let search_element = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this));
        // Here are three conditions:
        // First, If search_element is definitely not a string, we make no change.
        // Second, If search_element is definitely a string and its length is less
        // or equal than max inline matching sequence threshold, we could inline
        // the entire matching sequence.
        // Third, we try to inline, and have a runtime deopt if search_element is
        // not a string.
        let search_element_matcher = HeapObjectMatcher::new(search_element.to_Node_ptr());
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
            &raw const search_element_matcher.base,
        ) {
            let target_ref = HeapObjectMatcher::Ref(&raw const search_element_matcher, Self::broker(this)).base;
            if !ObjectRef::IsString(&raw const target_ref) {
                return Reducer::NoChange();
            }
            let search_element_string = ObjectRef::AsString(&raw const target_ref);
            if !StringRef::IsContentAccessible(&raw const search_element_string) {
                return Reducer::NoChange();
            }
            let length = StringRef::length(&raw const search_element_string) as i32;
            // If search_element's length is less or equal than
            // kMaxInlineMatchSequence, we inline the entire
            // matching sequence.
            if length <= Self::kMaxInlineMatchSequence {
                rt::local!(a, JSCallReducerAssembler);
                JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
                let _a = rt::guard(a);
                let subgraph =
                    JSCallReducerAssembler::ReduceStringPrototypeEndsWith_StringRef(a, search_element_string)
                        .to_Node_ptr();
                return Self::ReplaceWithSubgraph(this, a, subgraph);
            }
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a_2 = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceStringPrototypeEndsWith(a).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    /// ES section 21.1.3.1 String.prototype.charAt ( pos )
    pub unsafe fn ReduceStringPrototypeCharAt(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation
            && CallParameters::speculation_mode(p) != speculation_mode::kDisallowBoundsCheckSpeculation
        {
            return Reducer::NoChange();
        }
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let index = JSCallOrConstructNode::ArgumentOr(
            &raw const n.base,
            0,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraph::ZeroConstant(Self::jsgraph(this))),
        )
        .to_Node_ptr();
        // Attempt to constant fold the operation when we know
        // that receiver is a string and index is a number.
        let receiver_matcher = HeapObjectMatcher::new(receiver);
        let index_matcher = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(index);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const receiver_matcher.base) {
            let receiver_ref = HeapObjectMatcher::Ref(&raw const receiver_matcher, Self::broker(this));
            if !ObjectRef::IsString(&raw const receiver_ref.base) {
                return Reducer::NoChange();
            }
            let receiver_string = ObjectRef::AsString(&raw const receiver_ref.base);
            let is_content_accessible = StringRef::IsContentAccessible(&raw const receiver_string);
            let is_integer_in_max_range = FloatMatcher::<f64, 23>::IsInteger(&raw const index_matcher)
                && FloatMatcher::<f64, 23>::IsInRange(
                    &raw const index_matcher,
                    &0.0,
                    &(JSObject::kMaxElementIndex as f64),
                );
            if is_content_accessible && is_integer_in_max_range {
                rt::local!(a, JSCallReducerAssembler);
                JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
                let _a = rt::guard(a);
                let subgraph = JSCallReducerAssembler::ReduceStringPrototypeCharAt_StringRef(
                    a,
                    receiver_string,
                    rt::f64_to_u32(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(
                        &raw const index_matcher.base,
                    )),
                )
                .to_Node_ptr();
                return Self::ReplaceWithSubgraph(this, a, subgraph);
            }
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a_2 = rt::guard(a);
        let subgraph =
            JSCallReducerAssembler::ReduceStringPrototypeCharAt(a, CallParameters::speculation_mode(p)).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    pub unsafe fn ReduceStringPrototypeToLowerCaseIntl(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        let receiver = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                JSCallNodeBase::<997>::receiver(&raw const n),
                effect,
                control,
            ),
        );
        Node::ReplaceInput(node, 0, receiver);
        Node::ReplaceInput(node, 1, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 2, n.base.base.context().to_Node_ptr());
        Node::ReplaceInput(node, 3, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 5);
        NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::StringToLowerCaseIntl(Self::simplified(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceStringPrototypeToUpperCaseIntl(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        let receiver = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                JSCallNodeBase::<997>::receiver(&raw const n),
                effect,
                control,
            ),
        );
        Node::ReplaceInput(node, 0, receiver);
        Node::ReplaceInput(node, 1, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 2, n.base.base.context().to_Node_ptr());
        Node::ReplaceInput(node, 3, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 5);
        NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::StringToUpperCaseIntl(Self::simplified(this)));
        Reducer::Changed(node)
    }

    /// https://tc39.es/ecma262/#sec-string.fromcharcode
    pub unsafe fn ReduceStringFromCharCode(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) == 1 {
            let mut effect = n.base.base.effect();
            let control = n.base.base.control();
            let mut input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
            input = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::SpeculativeToNumber(
                        Self::simplified(this),
                        number_operation_hint::kNumberOrOddball,
                        CallParameters::feedback(p),
                    ),
                    input,
                    effect,
                    control,
                ),
            );
            let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringFromSingleCharCode(Self::simplified(this)),
                input,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_Node_ptr(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    /// https://tc39.es/ecma262/#sec-string.fromcodepoint
    pub unsafe fn ReduceStringFromCodePoint(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) != 1 {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        input = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckBounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                ),
                input,
                JSGraph::ConstantNoHole(Self::jsgraph(this), (0x10FFFFi32 + 1) as f64),
                effect,
                control,
            ),
        );
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringFromSingleCodePoint(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceStringPrototypeIterator(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        effect = TFGraph::NewNode_Operator_ptr_T_Node_ptr_Node_ptr_70::<Object>(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
            JSCallNodeBase::<997>::receiver(&raw const n),
            effect,
            control,
        );
        let receiver = effect;
        effect = TFGraph::NewNode_Operator_ptr_Node_ptr_T_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            JSOperatorBuilder::CreateStringIterator(Self::javascript(this)),
            receiver,
            JSGraph::NoContextConstant(Self::jsgraph(this)),
            effect,
        );
        let iterator = effect;
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, iterator, effect, control);
        AdvancedReducer::Replace(iterator)
    }

    pub unsafe fn ReduceStringPrototypeLocaleCompareIntl(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        // Signature: receiver.localeCompare(compareString, locales, options)
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1
            || JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) > 3
        {
            return Reducer::NoChange();
        }
        let m = HeapObjectMatcher::new(
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr(),
        );
        if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            return Reducer::NoChange();
        }
        let locales: DirectHandle<Object> = if HeapObjectMatcher::Is(
            &raw const m,
            &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        ) {
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(Self::factory(this) as *mut FactoryBase<Factory>),
            )
        } else {
            let ref_ = HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base;
            if !ObjectRef::IsString(&raw const ref_) {
                return Reducer::NoChange();
            }
            let mut sref = ObjectRef::AsString(&raw const ref_);
            let mut maybe_locales = StringRef::ObjectIfContentAccessible(&raw mut sref, Self::broker(this));
            if maybe_locales.__Cr_to_bool_const_b2e93() {
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                    *__Cr_optional_15d95::<Handle<String_>>::__Cr_op_deref_67575(&raw mut maybe_locales),
                )
            } else {
                return Reducer::NoChange();
            }
        };
        let options = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 2, Self::jsgraph(this));
        let m = HeapObjectMatcher::new(options.to_Node_ptr());
        if !HeapObjectMatcher::Is(
            &raw const m,
            &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        ) {
            return Reducer::NoChange();
        }
        if Intl::CompareStringsOptionsFor_LocalIsolate(
            JSHeapBroker::local_isolate_or_isolate(Self::broker(this)),
            locales,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(Self::factory(this) as *mut FactoryBase<Factory>),
            ),
        ) != intl_compare_strings_options::kTryFastPath
        {
            return Reducer::NoChange();
        }
        // Reshape the JSCall's value inputs to match StringLocaleCompareIntl's
        // input layout (target, receiver, compareString, locales, context,
        // frame_state), then swap the operator in place. In-place rewrite
        // preserves any IfException edge attached to the JSCall.
        Node::RemoveInput(node, JSCallOrConstructNode::FeedbackVectorIndex(&raw const n.base));
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) == 3 {
            Node::RemoveInput(node, JSCallOrConstructNode::ArgumentIndex(2)); // drop options
        } else if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) == 1 {
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                JSCallOrConstructNode::LastArgumentIndex(&raw const n.base).wrapping_add(1),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            ); // pad locales
        }
        NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::StringLocaleCompareIntl(Self::simplified(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceStringIteratorPrototypeNext(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let context = n.base.base.context().to_Node_ptr();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_STRING_ITERATOR_TYPE)
        {
            return Reducer::NoChange();
        }
        let string = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSStringIteratorString(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let mut index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSStringIteratorIndex(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            string,
        );
        // branch0: if (index < length)
        let check0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
            index,
            length,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check0,
            control,
        );
        let mut etrue0 = effect.base.to_Node_ptr();
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let done_true = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        etrue0 = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringFromCodePointAt(Self::simplified(this)),
            string,
            index,
            etrue0,
            if_true0,
        );
        let vtrue0 = etrue0;
        // Update iterator.[[NextIndex]]
        let char_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            vtrue0,
        );
        index = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            index,
            char_length,
        );
        etrue0 = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSStringIteratorIndex(),
                true,
            ),
            receiver,
            index,
            etrue0,
            if_true0,
        );
        let if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let vfalse0 = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let done_false = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true0,
                if_false0,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue0,
                effect,
                control,
            ),
        );
        let mut value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            vtrue0,
            vfalse0,
            control,
        );
        let done = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            done_true,
            done_false,
            control,
        );
        value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_c514(
                Self::graph(this),
                JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
                value,
                done,
                context,
                effect,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.concat
    pub unsafe fn ReduceStringPrototypeConcat(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let parameter_count = JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n);
        if parameter_count > 1 {
            return Reducer::NoChange();
        }
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                JSCallNodeBase::<997>::receiver(&raw const n),
                effect,
                control,
            ),
        );
        if parameter_count == 0 {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                receiver,
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
            );
            return AdvancedReducer::Replace(receiver);
        }
        let argument = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                JSCallOrConstructNode::Argument(&raw const n.base, 0),
                effect,
                control,
            ),
        );
        let receiver_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            receiver,
        );
        let argument_length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            argument,
        );
        let mut length = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            receiver_length,
            argument_length,
        );
        length = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckBounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    <Flags<u8>>::base_new_c7c33(),
                ),
                length,
                JSGraph::ConstantNoHole(Self::jsgraph(this), (String_::kMaxLength + 1) as f64),
                effect,
                control,
            ),
        );
        let value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringConcat(Self::simplified(this)),
            length,
            receiver,
            argument,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }
}

pub unsafe fn CreateStringCreateLazyDeoptContinuationFrameState(
    graph: *mut JSGraph,
    shared: SharedFunctionInfoRef,
    target: *mut Node,
    context: *mut Node,
    outer_frame_state: *mut Node,
) -> FrameState {
    let receiver = JSGraph::TdzHoleConstant(graph).to_Node_ptr();
    let mut stack_parameters: [*mut Node; 1] = [receiver];
    let stack_parameter_count = rt::len(&raw const stack_parameters) as i32;
    CreateJavaScriptBuiltinContinuationFrameState(
        graph,
        shared,
        builtin::StringCreateLazyDeoptContinuation,
        target,
        context,
        &raw mut stack_parameters as *const *mut Node,
        stack_parameter_count,
        outer_frame_state,
        continuation_frame_state_mode::LAZY,
    )
}

impl JSCallReducer {
    pub unsafe fn ReduceStringConstructor(this: *mut Self, node: *mut Node, constructor: JSFunctionRef) -> Reduction {
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node);
        if JSConstructNodeBase::<1004>::target(&raw const n).to_Node_ptr()
            != JSConstructNodeBase::<1004>::new_target(&raw const n).to_Node_ptr()
        {
            return Reducer::NoChange();
        }
        let context = n.base.base.context().to_Node_ptr();
        let mut frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let primitive_value: *mut Node;
        if JSConstructNodeBase::<1004>::compiler_ArgumentCount_const_394ce(&raw const n) == 0 {
            primitive_value = JSGraph::EmptyStringConstant(Self::jsgraph(this)).to_Node_ptr();
        } else {
            // Insert a construct stub frame into the chain of frame states. This will
            // reconstruct the proper frame when deoptimizing within the constructor.
            frame_state = CreateConstructInvokeStubFrameState(
                node,
                frame_state.base.base.to_Node_ptr(),
                JSFunctionRef::shared(&raw const constructor, (*this).broker_),
                context,
                Self::common(this),
                Self::graph(this),
            );
            // This continuation takes the newly created primitive string, and wraps it
            // in a string wrapper, matching CreateStringWrapper.
            let continuation_frame_state = CreateStringCreateLazyDeoptContinuationFrameState(
                Self::jsgraph(this),
                JSFunctionRef::shared(&raw const constructor, (*this).broker_),
                JSConstructNodeBase::<1004>::target(&raw const n).to_Node_ptr(),
                context,
                frame_state.base.base.to_Node_ptr(),
            )
            .base
            .base
            .to_Node_ptr();
            primitive_value = Effect::op_assign(
                &raw mut effect,
                Control::op_assign(
                    &raw mut control,
                    TFGraph::NewNode_TNode_Object_e866(
                        Self::graph(this),
                        JSOperatorBuilder::ToString(Self::javascript(this)),
                        JSCallOrConstructNode::Argument(&raw const n.base, 0),
                        context,
                        continuation_frame_state,
                        effect,
                        control,
                    ),
                ),
            );
            // Rewire potential exception edges.
            let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
            if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
                // Create appropriate {IfException} and {IfSuccess} nodes.
                let if_exception = TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::IfException(Self::common(this)),
                    effect,
                    control,
                );
                Control::op_assign(
                    &raw mut control,
                    TFGraph::NewNode_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::IfSuccess(Self::common(this)),
                        control,
                    ),
                );
                // Join the exception edges.
                let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 2),
                    if_exception,
                    on_exception,
                );
                let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    if_exception,
                    on_exception,
                    merge,
                );
                let phi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                    if_exception,
                    on_exception,
                    merge,
                );
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
                Node::ReplaceInput(merge, 1, on_exception);
                Node::ReplaceInput(ephi, 1, on_exception);
                Node::ReplaceInput(phi, 1, on_exception);
            }
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, control.base.to_Node_ptr());
        Node::ReplaceInput(node, 0, primitive_value);
        Node::ReplaceInput(node, 1, context);
        Node::ReplaceInput(node, 2, effect.base.to_Node_ptr());
        Node::TrimInputCount(node, 3);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::CreateStringWrapper(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReducePromiseConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(a, PromiseBuiltinReducerAssembler);
        PromiseBuiltinReducerAssembler::ctor(a, this, node);
        let _a = rt::guard(a);
        // We only inline when we have the executor.
        if PromiseBuiltinReducerAssembler::ConstructArity(a) < 1 {
            return Reducer::NoChange();
        }
        // Only handle builtins Promises, not subclasses.
        if PromiseBuiltinReducerAssembler::TargetInput(a).to_Node_ptr()
            != PromiseBuiltinReducerAssembler::NewTargetInput(a).to_Node_ptr()
        {
            return Reducer::NoChange();
        }
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        let subgraph = PromiseBuiltinReducerAssembler::ReducePromiseConstructor(a, Self::native_context(this));
        Self::ReplaceWithSubgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_Node_ptr())
    }

    /// Helper to verify promise receiver maps are as expected.
    /// On bailout from a reduction, be sure to return inference.NoChange().
    pub unsafe fn DoPromiseChecks(this: *mut Self, inference: *mut MapInference) -> bool {
        if !MapInference::HaveMaps(inference) {
            return false;
        }
        let receiver_maps = MapInference::GetMaps(inference);
        // Check whether all {receiver_maps} are JSPromise maps and
        // have the initial Promise.prototype as their [[Prototype]].
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(receiver_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(receiver_maps);
        while begin_1.op_ne(end_1) {
            let receiver_map = begin_1.op_deref();
            if !MapRef::IsJSPromiseMap(&raw const receiver_map) {
                return false;
            }
            let prototype = MapRef::prototype(&raw const receiver_map, Self::broker(this));
            if !ObjectRef::equals(
                &raw const prototype.base,
                NativeContextRef::promise_prototype(&Self::native_context(this), Self::broker(this)).base.base.base,
            ) {
                return false;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        true
    }

    /// https://tc39.es/ecma262/#sec-promise.prototype.catch
    pub unsafe fn ReducePromisePrototypeCatch(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !Self::DoPromiseChecks(this, inference) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnPromiseThenProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Massage the {node} to call "then" instead by first removing all inputs
        // following the onRejected parameter, and then filling up the parameters
        // to two inputs from the left with undefined.
        let target = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::promise_then(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        NodeProperties::ReplaceValueInput(node, target, 0);
        NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
        while arity > 1 {
            Node::RemoveInput(node, 3);
            arity -= 1;
        }
        while arity < 2 {
            Node::InsertInput(
                node,
                TFGraph::zone(Self::graph(this)),
                2,
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            arity += 1;
        }
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(arity) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                convert_receiver_mode::kNotNullOrUndefined,
                CallParameters::speculation_mode(p),
                call_feedback_relation::kUnrelated,
            ),
        );
        Reducer::Changed(node).FollowedBy(Self::ReducePromisePrototypeThen(this, node))
    }

    pub unsafe fn CreateClosureFromBuiltinSharedFunctionInfo(
        this: *mut Self,
        shared: SharedFunctionInfoRef,
        context: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let feedback_cell = FactoryBase::<Factory>::internal_many_closures_cell_60126(Isolate::factory(Self::isolate(
            this,
        ))
            as *mut FactoryBase<Factory>);
        TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            JSOperatorBuilder::CreateClosure(Self::javascript(this), shared),
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<FeedbackCell>(feedback_cell),
            ),
            context,
            effect,
            control,
        )
    }

    /// https://tc39.es/ecma262/#sec-promise.prototype.finally
    pub unsafe fn ReducePromisePrototypeFinally(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let on_finally =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !Self::DoPromiseChecks(this, inference) {
            return MapInference::NoChange(inference);
        }
        let receiver_maps = MapInference::GetMaps(inference);
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnPromiseThenProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnPromiseSpeciesProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Check if {on_finally} is callable, and if so wrap it into appropriate
        // closures that perform the finalization.
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsCallable(Self::simplified(this)),
            on_finally,
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_Node_ptr();
        let mut context = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::native_context(this).base.base.base,
            Self::broker(this),
        );
        let constructor = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        // Allocate shared context for the closures below.
        etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            JSOperatorBuilder::CreateFunctionContext(
                Self::javascript(this),
                ContextRef::scope_info(&Self::native_context(this).base, Self::broker(this)),
                PromiseBuiltins::kPromiseFinallyContextLength as i32 - Context::MIN_CONTEXT_SLOTS as i32,
                FUNCTION_SCOPE,
            ),
            context,
            etrue,
            if_true,
        );
        context = etrue;
        etrue = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForContextSlot(PromiseBuiltins::kOnFinallySlot as usize),
                true,
            ),
            context,
            on_finally,
            etrue,
            if_true,
        );
        etrue = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForContextSlot(PromiseBuiltins::kConstructorSlot as usize),
                true,
            ),
            context,
            constructor,
            etrue,
            if_true,
        );
        // Allocate the closure for the reject case.
        let promise_catch_finally = MakeRef_SharedFunctionInfo(
            Self::broker(this),
            Factory::promise_catch_finally_shared_fun(Self::factory(this)),
        );
        etrue = Self::CreateClosureFromBuiltinSharedFunctionInfo(this, promise_catch_finally, context, etrue, if_true);
        let catch_true = etrue;
        // Allocate the closure for the fulfill case.
        let promise_then_finally = MakeRef_SharedFunctionInfo(
            Self::broker(this),
            Factory::promise_then_finally_shared_fun(Self::factory(this)),
        );
        etrue = Self::CreateClosureFromBuiltinSharedFunctionInfo(this, promise_then_finally, context, etrue, if_true);
        let then_true = etrue;
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let efalse = effect.base.to_Node_ptr();
        let catch_false = on_finally;
        let then_false = on_finally;
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        let catch_finally = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            catch_true,
            catch_false,
            control,
        );
        let then_finally = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            then_true,
            then_false,
            control,
        );
        // At this point we definitely know that {receiver} has one of the
        // {receiver_maps}, so insert a MapGuard as a hint for the lowering
        // of the call to "then" below.
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::MapGuard(Self::simplified(this), *receiver_maps),
                receiver,
                effect,
                control,
            ),
        );
        // Massage the {node} to call "then" instead by first removing all inputs
        // following the onFinally parameter, and then replacing the only parameter
        // input with the {on_finally} value.
        let target = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::promise_then(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        NodeProperties::ReplaceValueInput(node, target, JSCallNodeBase::<997>::TargetIndex());
        NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
        NodeProperties::ReplaceControlInput(node, control.base.to_Node_ptr(), 0);
        while arity > 2 {
            Node::RemoveInput(node, 2);
            arity -= 1;
        }
        while arity < 2 {
            Node::InsertInput(node, TFGraph::zone(Self::graph(this)), 2, then_finally);
            arity += 1;
        }
        Node::ReplaceInput(node, 2, then_finally);
        Node::ReplaceInput(node, 3, catch_finally);
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(arity) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                convert_receiver_mode::kNotNullOrUndefined,
                CallParameters::speculation_mode(p),
                call_feedback_relation::kUnrelated,
            ),
        );
        Reducer::Changed(node).FollowedBy(Self::ReducePromisePrototypeThen(this, node))
    }

    pub unsafe fn ReducePromisePrototypeThen(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut on_fulfilled =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let mut on_rejected =
            JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !Self::DoPromiseChecks(this, inference) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        if !CompilationDependencies::DependOnPromiseSpeciesProtector(Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Check that {on_fulfilled} is callable.
        on_fulfilled = TFGraph::NewNode_Operator_ptr_Node_ptr_Node_ptr_T_70::<Undefined>(
            Self::graph(this),
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kTagged,
                branch_hint::kTrue,
                branch_semantics::kUnspecified,
            ),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::ObjectIsCallable(Self::simplified(this)),
                on_fulfilled,
            ),
            on_fulfilled,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        // Check that {on_rejected} is callable.
        on_rejected = TFGraph::NewNode_Operator_ptr_Node_ptr_Node_ptr_T_70::<Undefined>(
            Self::graph(this),
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kTagged,
                branch_hint::kTrue,
                branch_semantics::kUnspecified,
            ),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::ObjectIsCallable(Self::simplified(this)),
                on_rejected,
            ),
            on_rejected,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        // Create the resulting JSPromise.
        let mut promise = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect(
                Self::graph(this),
                JSOperatorBuilder::CreatePromise(Self::javascript(this)),
                context,
                effect,
            ),
        );
        // Chain {result} onto {receiver}.
        promise = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_47ac(
                Self::graph(this),
                JSOperatorBuilder::PerformPromiseThen(Self::javascript(this)),
                receiver,
                on_fulfilled,
                on_rejected,
                promise,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        // At this point we know that {promise} is going to have the
        // initial Promise map, since even if {PerformPromiseThen}
        // above called into the host rejection tracker, the {promise}
        // doesn't escape to user JavaScript. So bake this information
        // into the graph such that subsequent passes can use the
        // information for further optimizations.
        let promise_map = JSFunctionRef::initial_map(
            &NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::MapGuard(
                    Self::simplified(this),
                    ZoneCompactSet::<MapRef>::new_MapRef(promise_map),
                ),
                promise,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            promise,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(promise)
    }

    /// https://tc39.es/ecma262/#sec-promise.resolve
    pub unsafe fn ReducePromiseResolveTrampoline(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let value = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        // Only reduce when the receiver is guaranteed to be a JSReceiver.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAreJSReceiver(inference) {
            return Reducer::NoChange();
        }
        // Morph the {node} into a JSPromiseResolve operation.
        Node::ReplaceInput(node, 0, receiver);
        Node::ReplaceInput(node, 1, value);
        Node::ReplaceInput(node, 2, context);
        Node::ReplaceInput(node, 3, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 5, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 6);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::PromiseResolve(Self::javascript(this)));
        Reducer::Changed(node)
    }

    /// https://tc39.es/ecma262/#sec-typedarray-constructors
    pub unsafe fn ReduceTypedArrayConstructor(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        let n = JSConstructNodeBase::<1004>::compiler_new_Node_ptr_98690(node);
        let target = JSConstructNodeBase::<1004>::target(&raw const n).to_Node_ptr();
        let arg0 = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        let arg1 = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        let arg2 = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 2, Self::jsgraph(this)).to_Node_ptr();
        let new_target = JSConstructNodeBase::<1004>::new_target(&raw const n).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        frame_state = CreateConstructInvokeStubFrameState(
            node,
            frame_state.base.base.to_Node_ptr(),
            shared,
            context,
            Self::common(this),
            Self::graph(this),
        );
        // This continuation just returns the newly created JSTypedArray. We
        // pass tdz_hole as the receiver, just like the builtin construct stub
        // does in this case.
        let receiver = JSGraph::TdzHoleConstant(Self::jsgraph(this)).to_Node_ptr();
        let continuation_frame_state = CreateGenericLazyDeoptContinuationFrameState(
            Self::jsgraph(this),
            shared,
            target,
            context,
            receiver,
            frame_state.base.base.to_Node_ptr(),
        )
        .base
        .base
        .to_Node_ptr();
        let result = TFGraph::NewNode_Node_ptr_05c1(
            Self::graph(this),
            JSOperatorBuilder::CreateTypedArray(Self::javascript(this)),
            target,
            new_target,
            arg0,
            arg1,
            arg2,
            context,
            continuation_frame_state,
            effect,
            control,
        );
        AdvancedReducer::Replace(result)
    }

    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    pub unsafe fn ReduceTypedArrayPrototypeToStringTag(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        let mut values = ZoneVector::<*mut Node>::new(TFGraph::zone(Self::graph(this)));
        let mut effects = ZoneVector::<*mut Node>::new(TFGraph::zone(Self::graph(this)));
        let mut controls = ZoneVector::<*mut Node>::new(TFGraph::zone(Self::graph(this)));
        let smi_check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            receiver,
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            smi_check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(
                Self::simplified(this),
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            receiver,
            effect,
            control,
        );
        let receiver_map = effect;
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapBitField2()),
            receiver_map,
            effect,
            control,
        );
        let receiver_bit_field2 = effect;
        let mut receiver_elements_kind = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberShiftRightLogical(Self::simplified(this)),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                receiver_bit_field2,
                JSGraph::ConstantNoHole(Self::jsgraph(this), BitField_ElementsKind_2_6_u8::base_kMask_02778 as f64),
            ),
            JSGraph::ConstantNoHole(Self::jsgraph(this), base_kShift_e82a8 as f64),
        );
        // Offset the elements kind by FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        // so that the branch cascade below is turned into a simple table
        // switch by the ControlFlowOptimizer later.
        receiver_elements_kind = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(Self::jsgraph(this), FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as f64),
        );
        // To be converted into a switch by the ControlFlowOptimizer, the below
        // code requires that TYPED_ARRAYS and RAB_GSAB_TYPED_ARRAYS are consecutive.
        const {
            assert!(
                LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32 + 1
                    == FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (UINT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), UINT8_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (INT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), INT8_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (UINT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), UINT16_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (INT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), INT16_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (UINT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), UINT32_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (INT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), INT32_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (BIGUINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), BIGUINT64_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (BIGINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), BIGINT64_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (UINT8_CLAMPED_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), UINT8_CLAMPED_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (FLOAT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), FLOAT32_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (FLOAT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), FLOAT64_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (FLOAT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), FLOAT16_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_UINT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_UINT8_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_INT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_INT8_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_UINT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_UINT16_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_INT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_INT16_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_UINT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_UINT32_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_INT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_INT32_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_BIGUINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_BIGUINT64_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_BIGINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_BIGINT64_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_UINT8_CLAMPED_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_FLOAT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_FLOAT32_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_FLOAT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_FLOAT64_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                (RAB_GSAB_FLOAT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::GetTypedArrayStringTag(Self::broker(this), RAB_GSAB_FLOAT16_ELEMENTS).base.base.base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut controls,
            &mut TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut values,
            &mut JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut controls, &raw const control);
        let count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
        control = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), count),
            count,
            ZoneVector::<*mut Node>::front(&raw mut controls),
            false,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut effects, &raw const control);
        effect = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), count),
            count.wrapping_add(1),
            ZoneVector::<*mut Node>::front(&raw mut effects),
            false,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut values, &raw const control);
        let value = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, count),
            count.wrapping_add(1),
            ZoneVector::<*mut Node>::front(&raw mut values),
            false,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceArrayBufferViewByteLengthAccessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAre(inference, instance_type) {
            return MapInference::NoChange(inference);
        }
        rt::local!(elements_kinds, set_u8);
        set_u8::ctor(elements_kinds);
        let _elements_kinds = rt::guard(elements_kinds);
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range_1 = MapInference::GetMaps(inference);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let map = begin_1.op_deref();
                let kind = MapRef::elements_kind(&raw const map);
                set_u8::__Cr_insert_ElementsKind_ref_2b6bb(elements_kinds, &raw const kind);
                if IsRabGsabTypedArrayElementsKind(kind) {
                    maybe_rab_gsab = true;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::NoChange(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::ReduceArrayBufferViewAccessor(
                this,
                node,
                instance_type,
                &AccessBuilder::ForJSArrayBufferViewByteLength(),
                builtin,
            );
        }
        let p = CallParametersOf(Node::op(node));
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return MapInference::NoChange(inference);
        }
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let depended_on_detaching_protector =
            CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this));
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return MapInference::NoChange(inference);
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let typed_array = TNode::<JSTypedArray>::UncheckedCast(receiver);
        let mut length: TNode_Number = {
            rt::temp!(t_1, set_u8);
            JSGraphAssembler::ArrayBufferViewByteLength(
                a as *mut JSGraphAssembler,
                TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(typed_array),
                instance_type,
                {
                    set_u8::ctor_T(t_1.p(), elements_kinds);
                    t_1.live()
                },
                JSCallReducerAssembler::ContextInput(a),
            )
        };
        if !depended_on_detaching_protector {
            {
                rt::temp!(t_2, JSGraphAssembler_IfBuilder1_Number_Word32T);
                rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
                rt::temp!(t_4, __Cr_function_7c2b3<TNode_Number>);
                JSGraphAssembler::MachineSelectIf_Number(
                    t_2.p(),
                    a as *mut JSGraphAssembler,
                    JSGraphAssembler::ArrayBufferViewDetachedBit(
                        a as *mut JSGraphAssembler,
                        TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(typed_array),
                    ),
                );
                length = JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_Value_74523::<
                    { PhiMachineRepresentationOf_Number },
                >(JSGraphAssembler_IfBuilder1_Number_Word32T::ExpectFalse(
                    JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_Then_function_fn_ref_83e53(t_2.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_514f4(
                                t_3.p(),
                                JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729 { a },
                            );
                            t_3.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_17bca(
                                t_4.p(),
                                JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730 {
                                    length: &raw mut length,
                                },
                            );
                            t_4.live()
                        },
                    ),
                ));
            }
        }
        Self::ReplaceWithSubgraph(this, a, length.to_Node_ptr())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729 {
    pub a: *mut JSCallReducerAssembler,
}

impl JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberConstant((*this).a as *mut JSGraphAssembler, 0.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730 {
    pub length: *mut TNode_Number,
}

impl JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).length }
}

impl JSCallReducer {
    pub unsafe fn ReduceArrayBufferViewByteOffsetAccessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = NodeProperties::GetValueInput(node, 1);
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        Control::new(NodeProperties::GetControlInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAre(inference, instance_type) {
            return MapInference::NoChange(inference);
        }
        rt::local!(elements_kinds, set_u8);
        set_u8::ctor(elements_kinds);
        let _elements_kinds = rt::guard(elements_kinds);
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range_1 = MapInference::GetMaps(inference);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let map = begin_1.op_deref();
                let kind = MapRef::elements_kind(&raw const map);
                set_u8::__Cr_insert_ElementsKind_ref_2b6bb(elements_kinds, &raw const kind);
                if IsRabGsabTypedArrayElementsKind(kind) {
                    maybe_rab_gsab = true;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::NoChange(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::ReduceArrayBufferViewAccessor(
                this,
                node,
                instance_type,
                &AccessBuilder::ForJSArrayBufferViewByteOffset(),
                builtin,
            );
        }
        // TODO(v8:11111): Optimize for RAG/GSAB TypedArray/DataView.
        MapInference::NoChange(inference)
    }

    pub unsafe fn ReduceTypedArrayPrototypeLength(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 1);
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        Control::new(NodeProperties::GetControlInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return MapInference::NoChange(inference);
        }
        rt::local!(elements_kinds, set_u8);
        set_u8::ctor(elements_kinds);
        let _elements_kinds = rt::guard(elements_kinds);
        let mut maybe_rab_gsab = false;
        let range_1 = MapInference::GetMaps(inference);
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
        let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            let kind = MapRef::elements_kind(&raw const map);
            set_u8::__Cr_insert_ElementsKind_ref_2b6bb(elements_kinds, &raw const kind);
            if IsRabGsabTypedArrayElementsKind(kind) {
                maybe_rab_gsab = true;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::NoChange(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::ReduceArrayBufferViewAccessor(
                this,
                node,
                instance_types::JS_TYPED_ARRAY_TYPE,
                &AccessBuilder::ForJSTypedArrayByteLength(),
                builtin::TypedArrayPrototypeLength,
            );
        }
        if !MapInference::RelyOnMapsViaStability(inference, Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let typed_array = TNode::<JSTypedArray>::UncheckedCast(receiver);
        let mut length: TNode_Number = {
            rt::temp!(t_1, set_u8);
            set_u8::ctor_T(t_1.p(), elements_kinds);
            JSGraphAssembler::TypedArrayLength(
                a as *mut JSGraphAssembler,
                typed_array,
                t_1.live(),
                JSCallReducerAssembler::ContextInput(a),
            )
        };
        if !CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this)) {
            {
                rt::temp!(t_2, JSGraphAssembler_IfBuilder1_Number_Word32T);
                rt::temp!(t_3, __Cr_function_7c2b3<TNode_Number>);
                rt::temp!(t_4, __Cr_function_7c2b3<TNode_Number>);
                JSGraphAssembler::MachineSelectIf_Number(
                    t_2.p(),
                    a as *mut JSGraphAssembler,
                    JSGraphAssembler::ArrayBufferViewDetachedBit(
                        a as *mut JSGraphAssembler,
                        TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(typed_array),
                    ),
                );
                length = JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_Value_74523::<
                    { PhiMachineRepresentationOf_Number },
                >(JSGraphAssembler_IfBuilder1_Number_Word32T::ExpectFalse(
                    JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_Else_function_fn_ref_f138f(
                        JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_Then_function_fn_ref_83e53(t_2.live(), {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_792af(
                                t_3.p(),
                                JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819 { a },
                            );
                            t_3.live()
                        }),
                        {
                            __Cr_function_7c2b3::<TNode_Number>::__Cr_ctor_Lambda_void_Lambda_647_034fd(
                                t_4.p(),
                                JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820 { length: &raw mut length },
                            );
                            t_4.live()
                        },
                    ),
                ));
            }
        }
        Self::ReplaceWithSubgraph(this, a, length.to_Node_ptr())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819 {
    pub a: *mut JSCallReducerAssembler,
}

impl JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number {
        JSGraphAssembler::NumberConstant((*this).a as *mut JSGraphAssembler, 0.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820 {
    pub length: *mut TNode_Number,
}

impl JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Number { *(*this).length }
}

impl JSCallReducer {
    /// https://tc39.es/ecma262/#sec-number.isfinite
    pub unsafe fn ReduceNumberIsFinite(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsFiniteNumber(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.isfinite
    pub unsafe fn ReduceNumberIsInteger(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsInteger(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.issafeinteger
    pub unsafe fn ReduceNumberIsSafeInteger(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSafeInteger(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.isnan
    pub unsafe fn ReduceNumberIsNaN(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsNaN(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceWeakMapPrototypeGet(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) != 1 {
            return Reducer::NoChange();
        }
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        let key = NodeProperties::GetValueInput(node, 2);
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_WEAK_MAP_TYPE)
        {
            return Reducer::NoChange();
        }
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::WeakCollectionGet(Self::simplified(this)),
                receiver,
                key,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceMapPrototypeGet(this: *mut Self, node: *mut Node) -> Reduction {
        // We only optimize if we have target, receiver and key parameters.
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) != 1 {
            return Reducer::NoChange();
        }
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let mut control = Control::new(NodeProperties::GetControlInput(node, 0));
        let key = NodeProperties::GetValueInput(node, 2);
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_MAP_TYPE)
        {
            return Reducer::NoChange();
        }
        let table = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSCollectionTable()),
                receiver,
                effect,
                control,
            ),
        );
        let entry = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::FindOrderedCollectionEntry(Self::simplified(this), collection_kind::kMap),
                table,
                key,
                effect,
                control,
            ),
        );
        let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            entry,
            JSGraph::MinusOneConstant(Self::jsgraph(this)),
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        // Key not found.
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let etrue = effect.base.to_Node_ptr();
        let vtrue = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        // Key found.
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_Node_ptr();
        efalse = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadElement(
                Self::simplified(this),
                &AccessBuilder::ForOrderedHashMapEntryValue(),
            ),
            table,
            entry,
            efalse,
            if_false,
        );
        let vfalse = efalse;
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        let value = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            vtrue,
            vfalse,
            control,
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }
}

pub unsafe fn InstanceTypeForCollectionKind(kind: CollectionKind) -> InstanceType {
    match kind {
        collection_kind::kMap => return instance_types::JS_MAP_TYPE,
        collection_kind::kSet => return instance_types::JS_SET_TYPE,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSCallReducer {
    pub unsafe fn ReduceCollectionPrototypeHas(
        this: *mut Self,
        node: *mut Node,
        collection_kind: CollectionKind,
    ) -> Reduction {
        // We only optimize if we have target, receiver and key parameters.
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) != 1 {
            return Reducer::NoChange();
        }
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        let key = NodeProperties::GetValueInput(node, 2);
        let instance_type = InstanceTypeForCollectionKind(collection_kind);
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAre(inference, instance_type) {
            return Reducer::NoChange();
        }
        let table = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSCollectionTable()),
                receiver,
                effect,
                control,
            ),
        );
        let index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::FindOrderedCollectionEntry(Self::simplified(this), collection_kind),
                table,
                key,
                effect,
                control,
            ),
        );
        let mut value = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            index,
            JSGraph::MinusOneConstant(Self::jsgraph(this)),
        );
        value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
            value,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceMapPrototypeHas(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceCollectionPrototypeHas(this, node, collection_kind::kMap)
    }

    pub unsafe fn ReduceSetPrototypeHas(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceCollectionPrototypeHas(this, node, collection_kind::kSet)
    }

    pub unsafe fn ReduceCollectionIteration(
        this: *mut Self,
        node: *mut Node,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        let type_ = InstanceTypeForCollectionKind(collection_kind);
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAre(inference, type_) {
            return Reducer::NoChange();
        }
        let js_create_iterator = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                JSOperatorBuilder::CreateCollectionIterator(Self::javascript(this), collection_kind, iteration_kind),
                receiver,
                context,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            js_create_iterator,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(js_create_iterator)
    }

    pub unsafe fn ReduceCollectionPrototypeSize(
        this: *mut Self,
        node: *mut Node,
        collection_kind: CollectionKind,
    ) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        let type_ = InstanceTypeForCollectionKind(collection_kind);
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAre(inference, type_) {
            return Reducer::NoChange();
        }
        let table = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSCollectionTable()),
                receiver,
                effect,
                control,
            ),
        );
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForOrderedHashMapOrSetNumberOfElements(),
                ),
                table,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceCollectionIteratorPrototypeNext(
        this: *mut Self,
        node: *mut Node,
        entry_size: i32,
        empty_collection: Handle<HeapObject>,
        collection_iterator_instance_type_first: InstanceType,
        collection_iterator_instance_type_last: InstanceType,
    ) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // A word of warning to begin with: This whole method might look a bit
        // strange at times, but that's mostly because it was carefully handcrafted
        // to allow for full escape analysis and scalar replacement of both the
        // collection iterator object and the iterator results, including the
        // key-value arrays in case of Set/Map entry iteration.
        //
        // TODO(turbofan): Currently the escape analysis (and the store-load
        // forwarding) is unable to eliminate the allocations for the key-value
        // arrays in case of Set/Map entry iteration, and we should investigate
        // how to update the escape analysis / arrange the graph in a way that
        // this becomes possible.

        let receiver_instance_type: InstanceType;
        {
            rt::local!(inference, MapInference);
            MapInference::ctor(inference, Self::broker(this), receiver, effect);
            let _inference = rt::guard(inference);
            if !MapInference::HaveMaps(inference) {
                return Reducer::NoChange();
            }
            let receiver_maps = MapInference::GetMaps(inference);
            receiver_instance_type = MapRef::instance_type(&(*receiver_maps).op_index(0));
            let mut i: usize = 1;
            while i < (*receiver_maps).size::<ObjectData>() {
                if MapRef::instance_type(&(*receiver_maps).op_index(i)) != receiver_instance_type {
                    return MapInference::NoChange(inference);
                }
                i += 1;
            }
            if receiver_instance_type < collection_iterator_instance_type_first
                || receiver_instance_type > collection_iterator_instance_type_last
            {
                return MapInference::NoChange(inference);
            }
            MapInference::RelyOnMapsPreferStability(
                inference,
                Self::dependencies(this),
                Self::jsgraph(this),
                &raw mut effect,
                control,
                CallParameters::feedback(p),
            );
        }
        // Transition the JSCollectionIterator {receiver} if necessary
        // (i.e. there were certain mutations while we're iterating).
        let loop_ = Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Control_Control(
                Self::graph(this),
                CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                control,
                control,
            ),
        );
        let eloop = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Effect_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                effect,
                effect,
                loop_,
            ),
        );
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Terminate(Self::common(this)),
            eloop,
            loop_,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            terminate,
        );
        // Check if reached the final table of the {receiver}.
        let table = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorTable(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let next_table = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForOrderedHashMapOrSetNextTable(),
                ),
                table,
                effect,
                control,
            ),
        );
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            next_table,
        );
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
                check,
                control,
            ),
        );
        // Abort the {loop} when we reach the final table.
        let done_loop =
            TFGraph::NewNode_Control(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), control);
        let done_eloop = effect.base.to_Node_ptr();
        // Migrate to the {next_table} otherwise.
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Control(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), control),
        );
        // Self-heal the {receiver}s index.
        let mut index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorIndex(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::OrderedHashTableHealIndex);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().GetStackParameterCount(),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            <Flags<u8>>::base_new_T_a7beb(Operator::kEliminatable),
            stub_call_mode::kCallCodeObject,
        );
        index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_a9da(
                Self::graph(this),
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
                table,
                index,
                JSGraph::NoContextConstant(Self::jsgraph(this)),
                effect,
            ),
        );
        index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), (*TypeCache::Get()).kFixedArrayLengthType),
                index,
                effect,
                control,
            ),
        );
        // Update the {index} and {table} on the {receiver}.
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorIndex(),
                    true,
                ),
                receiver,
                index,
                effect,
                control,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorTable(),
                    true,
                ),
                receiver,
                next_table,
                effect,
                control,
            ),
        );
        // Tie the knot.
        Node::ReplaceInput(loop_, 1, control.base.to_Node_ptr());
        Node::ReplaceInput(eloop, 1, effect.base.to_Node_ptr());
        Control::op_assign(&raw mut control, done_loop);
        Effect::op_assign(&raw mut effect, done_eloop);
        // Get current index and table from the JSCollectionIterator {receiver}.
        let mut index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorIndex(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let table = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorTable(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        // Create the {JSIteratorResult} first to ensure that we always have
        // a dominating Allocate node for the allocation folding phase.
        let iterator_result = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_TNode_Undefined_4d52(
                Self::graph(this),
                JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
                JSGraph::UndefinedConstant(Self::jsgraph(this)),
                JSGraph::TrueConstant(Self::jsgraph(this)),
                context,
                effect,
            ),
        );
        // Look for the next non-holey key, starting from {index} in the {table}.
        let mut controls = rt::room!([*mut Node; 2]);
        let mut effects = rt::room!([*mut Node; 3]);
        // Compute the currently used capacity.
        let number_of_buckets = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForOrderedHashMapOrSetNumberOfBuckets(),
                ),
                table,
                effect,
                control,
            ),
        );
        let number_of_elements = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForOrderedHashMapOrSetNumberOfElements(),
                ),
                table,
                effect,
                control,
            ),
        );
        let number_of_deleted_elements = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForOrderedHashMapOrSetNumberOfDeletedElements(),
                ),
                table,
                effect,
                control,
            ),
        );
        let used_capacity = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            number_of_elements,
            number_of_deleted_elements,
        );
        // Skip holes and update the {index}.
        let loop_ = TFGraph::NewNode_Control_Control(
            Self::graph(this),
            CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
            control,
            control,
        );
        let eloop = TFGraph::NewNode_Effect_Effect_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            effect,
            effect,
            loop_,
        );
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Terminate(Self::common(this)),
            eloop,
            loop_,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            terminate,
        );
        let iloop = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            index,
            index,
            loop_,
        );
        index = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), (*TypeCache::Get()).kFixedArrayLengthType),
                iloop,
                eloop,
                control,
            ),
        );
        let check0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
            index,
            used_capacity,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            check0,
            loop_,
        );
        let if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let mut efalse0 = effect.base.to_Node_ptr();
        // Mark the {receiver} as exhausted.
        efalse0 = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(
                Self::simplified(this),
                &AccessBuilder::ForJSCollectionIteratorTable(),
                true,
            ),
            receiver,
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), empty_collection),
            efalse0,
            if_false0,
        );
        controls[0] = if_false0;
        effects[0] = efalse0;
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let mut etrue0 = effect.base.to_Node_ptr();
        // Load the key of the entry.
        let entry_start_position = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberMultiply(Self::simplified(this)),
                    index,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), entry_size as f64),
                ),
                number_of_buckets,
            ),
            JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                OrderedHashTable::<OrderedHashMap, 2>::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>() as f64,
            ),
        );
        etrue0 = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), &AccessBuilder::ForFixedArrayElement()),
            table,
            entry_start_position,
            etrue0,
            if_true0,
        );
        let entry_key = etrue0;
        // Advance the index.
        index = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
            index,
            JSGraph::OneConstant(Self::jsgraph(this)),
        );
        let check1 = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Hole>(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            entry_key,
            JSGraph::HashTableHoleConstant(Self::jsgraph(this)),
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check1,
            if_true0,
        );
        // Abort loop with resulting value.
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch1,
            ),
        );
        Effect::op_assign(&raw mut effect, etrue0);
        let mut value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), Type::NonInternal()),
                entry_key,
                effect,
                control,
            ),
        );
        let done = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        // Advance the index on the {receiver}.
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSCollectionIteratorIndex(),
                    true,
                ),
                receiver,
                index,
                effect,
                control,
            ),
        );
        // The actual {value} depends on the {receiver} iteration type.
        match receiver_instance_type {
            instance_types::JS_MAP_KEY_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => {}
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_c514(
                        Self::graph(this),
                        JSOperatorBuilder::CreateKeyValueArray(Self::javascript(this)),
                        value,
                        value,
                        context,
                        effect,
                    ),
                );
            }
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE => {
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadElement(
                            Self::simplified(this),
                            &AccessBuilder::ForFixedArrayElement(),
                        ),
                        table,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                            entry_start_position,
                            JSGraph::ConstantNoHole(Self::jsgraph(this), OrderedHashMap::kValueOffset as f64),
                        ),
                        effect,
                        control,
                    ),
                );
            }
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => {
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadElement(
                            Self::simplified(this),
                            &AccessBuilder::ForFixedArrayElement(),
                        ),
                        table,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                            entry_start_position,
                            JSGraph::ConstantNoHole(Self::jsgraph(this), OrderedHashMap::kValueOffset as f64),
                        ),
                        effect,
                        control,
                    ),
                );
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_c514(
                        Self::graph(this),
                        JSOperatorBuilder::CreateKeyValueArray(Self::javascript(this)),
                        entry_key,
                        value,
                        context,
                        effect,
                    ),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // Store final {value} and {done} into the {iterator_result}.
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSIteratorResultValue(),
                    true,
                ),
                iterator_result,
                value,
                effect,
                control,
            ),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSIteratorResultDone(),
                    true,
                ),
                iterator_result,
                done,
                effect,
                control,
            ),
        );
        controls[1] = control.base.to_Node_ptr();
        effects[1] = effect.base.to_Node_ptr();
        // Continue with next loop index.
        Node::ReplaceInput(
            loop_,
            1,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch1,
            ),
        );
        Node::ReplaceInput(eloop, 1, etrue0);
        Node::ReplaceInput(iloop, 1, index);
        let p_1 = &raw mut effects[2];
        *p_1 = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            2,
            &raw mut controls as *const *mut Node,
            false,
        );
        Control::op_assign(&raw mut control, *p_1);
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                3,
                &raw mut effects as *const *mut Node,
                false,
            ),
        );
        // Yield the final {iterator_result}.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            iterator_result,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(iterator_result)
    }

    pub unsafe fn ReduceArrayBufferIsView(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let value = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 0, Self::jsgraph(this)).to_Node_ptr();
        AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
        Node::ReplaceInput(node, 0, value);
        Node::TrimInputCount(node, 1);
        NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ObjectIsArrayBufferView(Self::simplified(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceArrayBufferViewAccessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        access: *const FieldAccess,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = TNode::<JSArrayBufferView>::UncheckedCast(NodeProperties::GetValueInput(node, 1));
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver.to_Node_ptr(), effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAre(inference, instance_type) {
            return MapInference::NoChange(inference);
        }
        if !MapInference::RelyOnMapsViaStability(inference, Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        let depended_on_detaching_protector =
            CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this));
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return MapInference::NoChange(inference);
        }
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, effect.base.to_Node_ptr(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        // Load the {receiver}s field.
        let mut value = JSCallReducerAssembler::EnterMachineGraph_UintPtrT_UintPtrT(
            a,
            JSGraphAssembler::LoadField_TNode_HeapObject::<UintPtrT>(
                a as *mut JSGraphAssembler,
                access,
                TNode::<HeapObject>::new_T::<JSArrayBufferView>(receiver),
            ),
            UseInfo::Word(),
        );
        // See if we can skip the detaching check.
        if !depended_on_detaching_protector {
            // Check whether {receiver}s JSArrayBuffer was detached.
            //
            // TODO(turbofan): Ideally we would bail out here if the {receiver}s
            // JSArrayBuffer was detached, but there's no way to guard against
            // deoptimization loops right now, since the JSCall {node} is usually
            // created from a LOAD_IC inlining, and so there's no CALL_IC slot
            // from which we could use the speculation bit.
            value = JSGraphAssembler::MachineSelect_UintPtrT(
                a as *mut JSGraphAssembler,
                JSGraphAssembler::ArrayBufferViewDetachedBit(a as *mut JSGraphAssembler, receiver),
                GraphAssembler::UintPtrConstant(a as *mut GraphAssembler, 0),
                value,
                branch_hint::kFalse,
            );
        }
        if builtin == builtin::TypedArrayPrototypeLength {
            let byte_length = value;
            // Divide the byte length by element size.
            let map = JSGraphAssembler::LoadMap(
                a as *mut JSGraphAssembler,
                TNode::<HeapObject>::UncheckedCast(receiver.to_Node_ptr()),
            );
            let elements_kind = JSGraphAssembler::LoadElementsKind(a as *mut JSGraphAssembler, map);
            let shift = JSGraphAssembler::LookupByteShiftForElementsKind(a as *mut JSGraphAssembler, elements_kind);
            value = TNode::<UintPtrT>::UncheckedCast(GraphAssembler::WordShr(
                a as *mut GraphAssembler,
                byte_length.to_Node_ptr(),
                GraphAssembler::ChangeUint32ToUintPtr(
                    a as *mut GraphAssembler,
                    SloppyTNode::<Uint32T>::internal_new_T_456_79adf(shift),
                )
                .to_Node_ptr(),
            ));
        }
        let result = JSCallReducerAssembler::ExitMachineGraph_Number_UintPtrT(
            a,
            value,
            MachineType::PointerRepresentation(),
            (*TypeCache::Get()).kJSTypedArrayLengthType,
        );
        Self::ReplaceWithSubgraph(this, a, result.to_Node_ptr())
    }

    pub unsafe fn ReduceDataViewAccess(
        this: *mut Self,
        node: *mut Node,
        access: JSCallReducer_DataViewAccess,
        element_type: ExternalArrayType,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        let element_size = ExternalArrayElementSize(element_type) as usize;
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let mut offset = JSCallOrConstructNode::ArgumentOr(
            &raw const n.base,
            0,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraph::ZeroConstant(Self::jsgraph(this))),
        )
        .to_Node_ptr();
        let mut value: *mut Node = std::ptr::null_mut::<Node>();
        if !Is64() && (element_type == kExternalBigInt64Array || element_type == kExternalBigUint64Array) {
            return Reducer::NoChange();
        }
        if access == js_call_reducer_data_view_access::kSet {
            value = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        }
        let endian_index: i32 = if access == js_call_reducer_data_view_access::kGet { 1 } else { 2 };
        let mut is_little_endian = JSCallOrConstructNode::ArgumentOr(
            &raw const n.base,
            endian_index,
            TNode::<Object>::new_T::<False>(JSGraph::FalseConstant(Self::jsgraph(this))),
        )
        .to_Node_ptr();
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        // Only do stuff if the {receiver} is really a DataView.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_DATA_VIEW_TYPE)
        {
            return Reducer::NoChange();
        }
        // Check that the {offset} is within range for the {receiver}.
        let m = HeapObjectMatcher::new(receiver);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            && ObjectRef::IsJSDataView(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            // We only deal with DataViews here whose [[ByteLength]] is at least
            // {element_size}, as for all other DataViews it'll be out-of-bounds.
            let dataview = ObjectRef::AsJSDataView(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            let length = JSDataViewRef::byte_length(&raw const dataview);
            if length < element_size {
                return Reducer::NoChange();
            }
            // Check that the {offset} is within range of the {length}.
            let mut byte_length =
                JSGraph::ConstantNoHole(Self::jsgraph(this), length.wrapping_sub(element_size.wrapping_sub(1)) as f64);
            offset = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kAllow64BitBounds),
                    ),
                    offset,
                    byte_length,
                    effect,
                    control,
                ),
            );
        } else {
            // We only deal with DataViews here that have Smi [[ByteLength]]s.
            let mut byte_length = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayBufferViewByteLength(),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            if element_size > 1 {
                // For non-byte accesses we also need to check that the {offset}
                // plus the {element_size}-1 fits within the given {byte_length}.
                // So to keep this as a single check on the {offset}, we subtract
                // the {element_size}-1 from the {byte_length} here (clamped to
                // positive safe integer range), and perform a check against that
                // with the {offset} below.
                byte_length = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                    JSGraph::ZeroConstant(Self::jsgraph(this)),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                        byte_length,
                        JSGraph::ConstantNoHole(Self::jsgraph(this), (element_size - 1) as f64),
                    ),
                );
            }
            // Check that the {offset} is within range of the {byte_length}.
            offset = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kAllow64BitBounds),
                    ),
                    offset,
                    byte_length,
                    effect,
                    control,
                ),
            );
        }
        // Coerce {is_little_endian} to boolean.
        is_little_endian = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
            is_little_endian,
        );
        // Coerce {value} to Number.
        if access == js_call_reducer_data_view_access::kSet {
            if element_type == kExternalBigInt64Array || element_type == kExternalBigUint64Array {
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::SpeculativeToBigInt(
                            Self::simplified(this),
                            big_int_operation_hint::kBigInt,
                            CallParameters::feedback(p),
                        ),
                        value,
                        effect,
                        control,
                    ),
                );
            } else {
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::SpeculativeToNumber(
                            Self::simplified(this),
                            number_operation_hint::kNumberOrOddball,
                            CallParameters::feedback(p),
                        ),
                        value,
                        effect,
                        control,
                    ),
                );
            }
        }
        // We need to retain either the {receiver} itself or its backing
        // JSArrayBuffer to make sure that the GC doesn't collect the raw
        // memory. We default to {receiver} here, and only use the buffer
        // if we anyways have to load it (to reduce register pressure).
        let mut buffer_or_receiver = receiver;
        let depend_on_detaching =
            CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this));
        let depend_on_mutable: bool = if access == js_call_reducer_data_view_access::kSet {
            CompilationDependencies::DependOnArrayBufferMutableProtector(Self::dependencies(this))
        } else {
            true
        };
        if !depend_on_detaching || !depend_on_mutable {
            // Get the underlying buffer and check that it has not been detached.
            let buffer = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayBufferViewBuffer(),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            // Bail out if the {buffer} was detached.
            let buffer_bit_field = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForJSArrayBufferBitField(),
                    ),
                    buffer,
                    effect,
                    control,
                ),
            );
            let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                    buffer_bit_field,
                    JSGraph::ConstantNoHole(
                        Self::jsgraph(this),
                        JSArrayBuffer::NotValidMask(if access == js_call_reducer_data_view_access::kSet {
                            typed_array_access_mode::kWrite
                        } else {
                            typed_array_access_mode::kRead
                        }) as f64,
                    ),
                ),
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            );
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kArrayBufferWasDetached,
                        CallParameters::feedback(p),
                    ),
                    check,
                    effect,
                    control,
                ),
            );
            // We can reduce register pressure by holding on to the {buffer}
            // now to retain the backing store memory.
            buffer_or_receiver = buffer;
        }
        // Load the {receiver}s data pointer.
        let data_pointer = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(
                    Self::simplified(this),
                    &AccessBuilder::ForJSDataViewDataPointer(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        match access {
            js_call_reducer_data_view_access::kGet => {
                // Perform the load.
                value = Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_0334(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadDataViewElement(Self::simplified(this), &raw const element_type),
                        buffer_or_receiver,
                        data_pointer,
                        offset,
                        is_little_endian,
                        effect,
                        control,
                    ),
                );
            }
            js_call_reducer_data_view_access::kSet => {
                // Perform the store.
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_4616(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreDataViewElement(
                            Self::simplified(this),
                            &raw const element_type,
                        ),
                        buffer_or_receiver,
                        data_pointer,
                        offset,
                        value,
                        is_little_endian,
                        effect,
                        control,
                    ),
                );
                value = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            }
            _ => {}
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        Reducer::Changed(value)
    }

    /// ES6 section 18.2.2 isFinite ( number )
    pub unsafe fn ReduceGlobalIsFinite(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        input = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    Self::simplified(this),
                    number_operation_hint::kNumberOrOddball,
                    CallParameters::feedback(p),
                ),
                input,
                effect,
                control,
            ),
        );
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberIsFinite(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 18.2.3 isNaN ( number )
    pub unsafe fn ReduceGlobalIsNaN(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        input = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeToNumber(
                    Self::simplified(this),
                    number_operation_hint::kNumberOrOddball,
                    CallParameters::feedback(p),
                ),
                input,
                effect,
                control,
            ),
        );
        let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberIsNaN(Self::simplified(this)),
            input,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 20.3.4.10 Date.prototype.getTime ( )
    pub unsafe fn ReduceDatePrototypeGetTime(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 1);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_DATE_TYPE)
        {
            return Reducer::NoChange();
        }
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSDateValue()),
                receiver,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// https://tc39.es/ecma262/#sec-date.prototype.getdate
    /// https://tc39.es/ecma262/#sec-date.prototype.getday
    /// https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    /// https://tc39.es/ecma262/#sec-date.prototype.gethours
    /// https://tc39.es/ecma262/#sec-date.prototype.getminutes
    /// https://tc39.es/ecma262/#sec-date.prototype.getmonth
    /// https://tc39.es/ecma262/#sec-date.prototype.getseconds
    pub unsafe fn ReduceDatePrototypeGetField(this: *mut Self, node: *mut Node, field: JSDate_FieldIndex) -> Reduction {
        if !(*v8_flags.p()).turbofan_inline_date_accessors.to_bool() {
            return Reducer::NoChange();
        }
        let receiver = NodeProperties::GetValueInput(node, 1);
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || !MapInference::AllOfInstanceTypesAre(inference, instance_types::JS_DATE_TYPE)
        {
            return Reducer::NoChange();
        }
        if !CompilationDependencies::DependOnNoDateTimeConfigurationChangeProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        rt::local!(gasm, JSGraphAssembler);
        JSGraphAssembler::ctor(
            gasm,
            Self::broker(this),
            Self::jsgraph(this),
            MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
            branch_semantics::kJS,
            &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
            false,
        );
        let _gasm = rt::guard(gasm);
        GraphAssembler::InitializeEffectControl(
            gasm as *mut GraphAssembler,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        let value = JSGraphAssembler::LoadField_TNode_HeapObject::<Object>(
            gasm,
            &AccessBuilder::ForJSDateField(field),
            TNode::<HeapObject>::UncheckedCast(receiver),
        )
        .to_Node_ptr();
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_Node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 20.3.3.1 Date.now ( )
    pub unsafe fn ReduceDateNow(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::DateNow(Self::simplified(this)),
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    /// ES6 section 20.1.2.13 Number.parseInt ( string, radix )
    pub unsafe fn ReduceNumberParseInt(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            let value = JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr();
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let object = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let radix = JSCallOrConstructNode::ArgumentOrUndefined(&raw const n.base, 1, Self::jsgraph(this)).to_Node_ptr();
        // Try constant-folding when input is a string constant.
        let object_matcher = HeapObjectMatcher::new(object);
        let radix_object_matcher = HeapObjectMatcher::new(radix);
        let radix_number_matcher = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(radix);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const object_matcher.base)
            && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const object_matcher, Self::broker(this)).base)
            && (HeapObjectMatcher::Is(
                &raw const radix_object_matcher,
                &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            ) || ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(
                &raw const radix_number_matcher.base,
            ))
        {
            let mut input_value =
                ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const object_matcher, Self::broker(this)).base);
            // {undefined} is treated same as 0.
            let radix_value: i32 = if HeapObjectMatcher::Is(
                &raw const radix_object_matcher,
                &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            ) {
                0
            } else {
                DoubleToInt32(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(
                    &raw const radix_number_matcher.base,
                ))
            };
            if radix_value != 0 && (radix_value < 2 || radix_value > 36) {
                let value = JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr();
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(value);
            }
            let mut number = StringRef::ToInt(&raw mut input_value, Self::broker(this), radix_value);
            if number.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let result = TFGraph::NewNode(
                    Self::graph(this),
                    CommonOperatorBuilder::NumberConstant(
                        Self::common(this),
                        *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut number),
                    ),
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    result,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(result);
            }
        }
        Node::ReplaceInput(node, 0, object);
        Node::ReplaceInput(node, 1, radix);
        Node::ReplaceInput(node, 2, context);
        Node::ReplaceInput(node, 3, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 5, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 6);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ParseInt(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceRegExpPrototypeTest(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if (*v8_flags.p()).force_slow_path.to_bool() {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let regexp = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        // Only the initial JSRegExp map is valid here, since the following lastIndex
        // check as well as the lowered builtin call rely on a known location of the
        // lastIndex field.
        let regexp_initial_map = JSFunctionRef::initial_map(
            &NativeContextRef::regexp_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), regexp, effect);
        let _inference = rt::guard(inference);
        if !MapInference::Is(inference, regexp_initial_map) {
            return MapInference::NoChange(inference);
        }
        let regexp_maps = MapInference::GetMaps(inference);
        let mut access_infos = ZoneVector::<PropertyAccessInfo>::new(TFGraph::zone(Self::graph(this)));
        rt::local!(access_info_factory, AccessInfoFactory);
        AccessInfoFactory::ctor(access_info_factory, Self::broker(this), TFGraph::zone(Self::graph(this)));
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(regexp_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(regexp_maps);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            {
                rt::local!(t_1, PropertyAccessInfo);
                JSHeapBroker::GetPropertyAccessInfo(
                    t_1,
                    Self::broker(this),
                    map,
                    JSHeapBroker::exec_string(Self::broker(this)).base.base,
                    access_mode::kLoad,
                    OptionalRef::<ObjectRef>::new(),
                );
                ZoneVector::<PropertyAccessInfo>::internal_push_back_PropertyAccessInfo_ref_1bdfe(
                    &raw mut access_infos,
                    t_1,
                );
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        rt::local!(ai_exec, PropertyAccessInfo);
        {
            rt::local!(t_2, ZoneVector<PropertyAccessInfo>);
            ZoneVector::<PropertyAccessInfo>::ctor_ZoneVector_PropertyAccessInfo_ref(t_2, &raw const access_infos);
            AccessInfoFactory::FinalizePropertyAccessInfosAsOne(ai_exec, access_info_factory, t_2, access_mode::kLoad);
        }
        if PropertyAccessInfo::IsInvalid(ai_exec) {
            return MapInference::NoChange(inference);
        }
        if !PropertyAccessInfo::IsFastDataConstant(ai_exec) {
            return MapInference::NoChange(inference);
        }
        // Do not reduce if the exec method is not on the prototype chain.
        let holder = PropertyAccessInfo::holder(ai_exec);
        if !holder.has_value() {
            return MapInference::NoChange(inference);
        }
        // Bail out if the exec method is not the original one.
        if PropertyAccessInfo::field_representation(ai_exec).IsDouble() {
            return MapInference::NoChange(inference);
        }
        let constant = JSObjectRef::GetOwnFastConstantDataProperty(
            OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(&mut holder.compiler_op_arrow_const_649d4()),
            Self::broker(this),
            PropertyAccessInfo::field_representation(ai_exec),
            PropertyAccessInfo::field_index(ai_exec),
            Self::dependencies(this),
        );
        if !constant.has_value()
            || !ObjectRef::equals(
                OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(&mut constant.compiler_op_arrow_const_e4f7d()),
                NativeContextRef::regexp_exec_function(&Self::native_context(this), Self::broker(this))
                    .base
                    .base
                    .base
                    .base,
            )
        {
            return MapInference::NoChange(inference);
        }
        // Add proper dependencies on the {regexp}s [[Prototype]]s.
        CompilationDependencies::DependOnStablePrototypeChains(
            Self::dependencies(this),
            PropertyAccessInfo::lookup_start_object_maps(ai_exec),
            kStartAtPrototype,
            OptionalRef::<JSObjectRef>::new_JSObjectRef(holder.compiler_value_const_7dc3a()),
        );
        MapInference::RelyOnMapsPreferStability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        let search = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let search_string = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), CallParameters::feedback(p)),
                search,
                effect,
                control,
            ),
        );
        let lastIndex = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSRegExpLastIndex()),
                regexp,
                effect,
                control,
            ),
        );
        let lastIndexSmi = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), CallParameters::feedback(p)),
                lastIndex,
                effect,
                control,
            ),
        );
        let is_positive = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this)),
            JSGraph::ZeroConstant(Self::jsgraph(this)),
            lastIndexSmi,
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kNotASmi,
                    CallParameters::feedback(p),
                ),
                is_positive,
                effect,
                control,
            ),
        );
        Node::ReplaceInput(node, 0, regexp);
        Node::ReplaceInput(node, 1, search_string);
        Node::ReplaceInput(node, 2, context);
        Node::ReplaceInput(node, 3, frame_state.base.base.to_Node_ptr());
        Node::ReplaceInput(node, 4, effect.base.to_Node_ptr());
        Node::ReplaceInput(node, 5, control.base.to_Node_ptr());
        Node::TrimInputCount(node, 6);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::RegExpTest(Self::javascript(this)));
        Reducer::Changed(node)
    }

    /// https://tc39.es/ecma262/#sec-number-constructor
    pub unsafe fn ReduceNumberConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let value = JSCallOrConstructNode::ArgumentOr(
            &raw const n.base,
            0,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(JSGraph::ZeroConstant(Self::jsgraph(this))),
        )
        .to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        // Create the artificial frame state in the middle of the Number constructor.
        let shared_info = JSFunctionRef::shared(
            &NativeContextRef::number_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let continuation_frame_state = CreateGenericLazyDeoptContinuationFrameState(
            Self::jsgraph(this),
            shared_info,
            target,
            context,
            receiver,
            frame_state.base.base.to_Node_ptr(),
        )
        .base
        .base
        .to_Node_ptr();
        // Convert the {value} to a Number.
        NodeProperties::ReplaceValueInputs(node, value);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ToNumberConvertBigInt(Self::javascript(this)));
        NodeProperties::ReplaceFrameStateInput(node, continuation_frame_state);
        Reducer::Changed(node)
    }

    /// https://tc39.es/ecma262/#sec-bigint-constructor
    pub unsafe fn ReduceBigIntConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        if !MachineOperatorBuilder::Is64(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)) {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 1 {
            return Reducer::NoChange();
        }
        let target = JSCallNodeBase::<997>::target(&raw const n).to_Node_ptr();
        let receiver = JSCallNodeBase::<997>::receiver(&raw const n).to_Node_ptr();
        let value = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let context = n.base.base.context().to_Node_ptr();
        let frame_state = n.base.base.frame_state();
        // Create the artificial frame state in the middle of the BigInt constructor.
        let shared_info = JSFunctionRef::shared(
            &NativeContextRef::bigint_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let continuation_frame_state = CreateGenericLazyDeoptContinuationFrameState(
            Self::jsgraph(this),
            shared_info,
            target,
            context,
            receiver,
            frame_state.base.base.to_Node_ptr(),
        )
        .base
        .base
        .to_Node_ptr();
        // Convert the {value} to a BigInt.
        NodeProperties::ReplaceValueInputs(node, value);
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ToBigIntConvertNumber(Self::javascript(this)));
        NodeProperties::ReplaceFrameStateInput(node, continuation_frame_state);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceBigIntAsN(this: *mut Self, node: *mut Node, builtin: Builtin) -> Reduction {
        if !MachineOperatorBuilder::Is64(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)) {
            return Reducer::NoChange();
        }
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let p = JSCallNodeBase::<997>::Parameters(&raw const n);
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return Reducer::NoChange();
        }
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) < 2 {
            return Reducer::NoChange();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let bits = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        let mut value = JSCallOrConstructNode::Argument(&raw const n.base, 1).to_Node_ptr();
        let matcher = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(bits);
        if FloatMatcher::<f64, 23>::IsInteger(&raw const matcher)
            && FloatMatcher::<f64, 23>::IsInRange(&raw const matcher, &0.0, &64.0)
        {
            let bits_value: i32 =
                rt::f64_to_i32(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const matcher.base));
            value = Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    if builtin == builtin::BigIntAsIntN {
                        SimplifiedOperatorBuilder::SpeculativeBigIntAsIntN(
                            Self::simplified(this),
                            bits_value,
                            CallParameters::feedback(p),
                        )
                    } else {
                        SimplifiedOperatorBuilder::SpeculativeBigIntAsUintN(
                            Self::simplified(this),
                            bits_value,
                            CallParameters::feedback(p),
                        )
                    },
                    value,
                    effect,
                    control,
                ),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_Node_ptr(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn TryReduceJSCallMathMinMaxWithArrayLike(
        this: *mut Self,
        node: *mut Node,
    ) -> __Cr_optional_15d95<Reduction> {
        if !(*v8_flags.p()).turbo_optimize_math_minmax.to_bool() {
            return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let n = JSCallNodeBase::<999>::compiler_new_Node_ptr_3024e(node);
        let p = JSCallNodeBase::<999>::Parameters(&raw const n);
        let target = JSCallNodeBase::<999>::target(&raw const n).to_Node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if CallParameters::speculation_mode(p) != speculation_mode::kAllowSpeculation {
            return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if JSCallNodeBase::<999>::compiler_ArgumentCount_const_fe339(&raw const n) != 1 {
            return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
            return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        // These ops are handled by ReduceCallOrConstructWithArrayLikeOrSpread.
        // IrOpcode::kJSCreateEmptyLiteralArray is not included, since arguments_list
        // for Math.min/min is not likely to keep empty.
        let arguments_list = JSCallOrConstructNode::Argument(&raw const n.base, 0).to_Node_ptr();
        if Node::opcode(arguments_list) == IrOpcode::kJSCreateLiteralArray
            || Node::opcode(arguments_list) == IrOpcode::kJSCreateArguments
        {
            return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let m = HeapObjectMatcher::new(target);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let target_ref = HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base;
            if ObjectRef::IsJSFunction(&raw const target_ref) {
                let function = ObjectRef::AsJSFunction(&raw const target_ref);
                // Don't inline cross native context.
                if !ObjectRef::equals(
                    &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                    Self::native_context(this).base.base.base,
                ) {
                    return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
                }
                let shared = JSFunctionRef::shared(&raw const function, Self::broker(this));
                let builtin: Builtin = if SharedFunctionInfoRef::HasBuiltinId(&raw const shared) {
                    SharedFunctionInfoRef::builtin_id(&raw const shared)
                } else {
                    builtin::NoBuiltinId
                };
                if builtin == builtin::MathMax || builtin == builtin::MathMin {
                    return __Cr_optional_15d95::<Reduction>::__Cr_new_T_389_124fd(
                        Self::ReduceJSCallMathMinMaxWithArrayLike(this, node, builtin),
                    );
                } else {
                    return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
                }
            }
        }
        // Try specialize the JSCallWithArrayLike node with feedback target.
        if ShouldUseCallICFeedback(target)
            && CallParameters::feedback_relation(p) == call_feedback_relation::kTarget
            && (*CallParameters::feedback(p)).IsValid()
        {
            let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), CallParameters::feedback(p));
            if (*feedback).IsInsufficient() {
                return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
            }
            let feedback_target = CallFeedback::target(ProcessedFeedback::AsCall(feedback));
            if feedback_target.has_value()
                && MapRef::is_callable(&HeapObjectRef::map(
                    OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                        &mut feedback_target.compiler_op_arrow_const_7a341(),
                    ),
                    Self::broker(this),
                ))
            {
                let target_function = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    feedback_target.compiler_op_deref_const_5b020().base,
                    Self::broker(this),
                );
                let target_ref = feedback_target.compiler_value_const_186cd().base;
                if !ObjectRef::IsJSFunction(&raw const target_ref) {
                    return __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt);
                }
                let function = ObjectRef::AsJSFunction(&raw const target_ref);
                let shared = JSFunctionRef::shared(&raw const function, Self::broker(this));
                let builtin: Builtin = if SharedFunctionInfoRef::HasBuiltinId(&raw const shared) {
                    SharedFunctionInfoRef::builtin_id(&raw const shared)
                } else {
                    builtin::NoBuiltinId
                };
                if builtin == builtin::MathMax || builtin == builtin::MathMin {
                    // Check that the {target} is still the {target_function}.
                    let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                        target,
                        target_function,
                    );
                    Effect::op_assign(
                        &raw mut effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckIf(
                                Self::simplified(this),
                                deoptimize_reason::kWrongCallTarget,
                                &FeedbackSource::new(),
                            ),
                            check,
                            effect,
                            control,
                        ),
                    );
                    // Specialize the JSCallWithArrayLike node to the {target_function}.
                    NodeProperties::ReplaceValueInput(node, target_function, JSCallNodeBase::<999>::TargetIndex());
                    NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
                    // Try to further reduce the Call MathMin/Max with double array.
                    return __Cr_optional_15d95::<Reduction>::__Cr_new_T_389_124fd(
                        Reducer::Changed(node)
                            .FollowedBy(Self::ReduceJSCallMathMinMaxWithArrayLike(this, node, builtin)),
                    );
                }
            }
        }
        __Cr_optional_15d95::<Reduction>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }

    pub unsafe fn ReduceJSCallMathMinMaxWithArrayLike(this: *mut Self, node: *mut Node, builtin: Builtin) -> Reduction {
        rt::local!(a, JSCallReducerAssembler);
        JSCallReducerAssembler::ctor(a, this, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        let _a = rt::guard(a);
        let subgraph = JSCallReducerAssembler::ReduceJSCallMathMinMaxWithArrayLike(a, builtin).to_Node_ptr();
        Self::ReplaceWithSubgraph(this, a, subgraph)
    }

    pub unsafe fn ReduceGetContinuationPreservedEmbedderData(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::GetContinuationPreservedEmbedderData(Self::simplified(this)),
                effect,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(node)
    }

    pub unsafe fn ReduceSetContinuationPreservedEmbedderData(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBase::<997>::compiler_new_Node_ptr_08751(node);
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if JSCallNodeBase::<997>::compiler_ArgumentCount_const_9a1f4(&raw const n) == 0 {
            return Reducer::NoChange();
        }
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Operator_ptr_T_Effect_70::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::SetContinuationPreservedEmbedderData(Self::simplified(this)),
                JSCallOrConstructNode::Argument(&raw const n.base, 0),
                effect,
            ),
        );
        let value = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(node)
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }

    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(Self::broker(this))
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

/// Performs strength reduction on {JSConstruct} and {JSCall} nodes,
/// which might allow inlining or other optimizations to be performed afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub temp_zone_: *mut Zone,
    pub flags_: Flags<u32>,
    pub waitlist_: __Cr_set_Node_ptr_b0570,
    /// For preventing infinite recursion via ReduceJSCallWithArrayLikeOrSpread.
    pub generated_calls_with_array_like_or_spread_: unordered_set_Node_ptr,
    pub wasm_native_module_for_inlining_: *const NativeModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer_vtable {
    pub destroy: unsafe fn(*mut JSCallReducer),
    pub delete: unsafe fn(*mut JSCallReducer),
    pub reducer_name: unsafe fn(*const JSCallReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut JSCallReducer),
    pub Reduce: unsafe fn(*mut JSCallReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for JSCallReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducer) { JSCallReducer::dtor(this) }
}

pub static JSCallReducer_VTABLE: rt::Const<(rt::VTable<JSCallReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducer_vtable {
        destroy: JSCallReducer::dtor,
        delete: |p0| unsafe {
            JSCallReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSCallReducer::reducer_name,
        Finalize: JSCallReducer::Finalize,
        Reduce: JSCallReducer::Reduce,
    },
},));

impl JSCallReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_Node_ptr::__Cr_dtor_eee2f(&raw mut (*this).generated_calls_with_array_like_or_spread_);
        __Cr_set_Node_ptr_b0570::__Cr_dtor_573f9(&raw mut (*this).waitlist_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }
}

/// Flags that control the mode of operation.
pub type JSCallReducer_Flag = u32;
impl JSCallReducer {
    pub const kNoFlags: JSCallReducer_Flag = 0;
    pub const kBailoutOnUninitialized: JSCallReducer_Flag = 1 << 0;
    pub const kInlineJSToWasmCalls: JSCallReducer_Flag = 1 << 1;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        temp_zone: *mut Zone,
        flags: Flags<u32>,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSCallReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).temp_zone_ = temp_zone;
        (*this).flags_ = flags;
        __Cr_set_Node_ptr_b0570::ctor(&raw mut (*this).waitlist_);
        (*this).generated_calls_with_array_like_or_spread_ = unordered_set_Node_ptr::new();
        (*this).wasm_native_module_for_inlining_ = std::ptr::null::<NativeModule>();
    }

    /// Max string length for inlining entire match sequence for
    /// String.prototype.startsWith in JSCallReducer.
    pub const kMaxInlineMatchSequence: i32 = 3;

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSCallReducer".as_ptr() }

    /// JSCallReducer outsources much work to a graph assembler.
    #[inline]
    pub unsafe fn RevisitForGraphAssembler(this: *mut Self, node: *mut Node) {
        AdvancedReducer::Revisit(this as *mut AdvancedReducer, node);
    }

    #[inline]
    pub unsafe fn ZoneForGraphAssembler(this: *const Self) -> *mut Zone { Self::temp_zone(this) }

    #[inline]
    pub unsafe fn JSGraphForGraphAssembler(this: *const Self) -> *mut JSGraph { Self::jsgraph(this) }

    #[inline]
    pub unsafe fn has_js_wasm_calls(this: *const Self) -> bool { !(*this).wasm_native_module_for_inlining_.is_null() }

    #[inline]
    pub unsafe fn wasm_native_module_for_inlining(this: *const Self) -> *const NativeModule {
        (*this).wasm_native_module_for_inlining_
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}

pub type JSCallReducer_ArrayIteratorKind = i32;
pub mod js_call_reducer_array_iterator_kind {
    pub const kArrayLike: i32 = 0;
    pub const kTypedArray: i32 = 1;
}

pub type JSCallReducer_StringIndexOfIncludesVariant = i32;
pub mod js_call_reducer_string_index_of_includes_variant {
    pub const kIncludes: i32 = 0;
    pub const kIndexOf: i32 = 1;
}

pub type JSCallReducer_DataViewAccess = i32;
pub mod js_call_reducer_data_view_access {
    pub const kGet: i32 = 0;
    pub const kSet: i32 = 1;
}

impl JSCallReducer {
    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn temp_zone(this: *const Self) -> *mut Zone { (*this).temp_zone_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u32> { (*this).flags_ }
}
