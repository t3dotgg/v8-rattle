// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag, is64};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::tuple::{TupleBoolV, TupleV, tuple_0};
use crate::lib::type_traits::CallWithIndex;
use crate::lib::utility::pair;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check_3, check_eq_4, check_ge_4, unimplemented, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, JSDispatchHandle, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_2, vector_of_array_ref};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, CallTrampolineDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2,
    IterableToFixedArrayForWasmDescriptor, StaticCallInterfaceDescriptor, WasmFXReturnDescriptor,
    WasmFloat32ToNumberDescriptor, WasmFloat64ToTaggedDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, MachineSignature, Signature};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    BranchHint, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, DOUBLE_ALIGNMENT, PLACEHOLDER_DISPATCH_HANDLE_STATIC,
    STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE, StubCallMode, TAGGED_SIZE,
    WEAK_HEAP_OBJECT_MASK, js_parameter_count,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    Asm_4, AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterfaceWasmInJSInliningReducer,
    AssemblerWasmInJSInliningReducer, Bind, Branch, BranchAndBind, Call, CatchScopeImpl, ConditionWithHint,
    ControlFlowHelperIfState, ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer, CurrentBlock,
    Data, EmitProjectionReducer, GeneratingUnreachableOperations, Goto, GraphEmitter, GraphZone, HeapConstant, Label,
    LabelBase, LabelBaseLikelyness, LabelBase_2, Load, LoadInstanceTypeField, LoadMapField, LoadRootRegister, NewBlock,
    ObjectIs, OutputGraph, PhiOpIndex, ReduceIfReachableChange, ReduceIfReachableComparison, ReduceIfReachableShift,
    ReduceIfReachableWordBinop, ReducePhi, ReduceProjection, ReducerBase, RelocatableWasmBuiltinCallTarget, Resolve,
    ScopedVar, SmiConstant, StackBottom, Var, Word32Constant,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::PhaseZone;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if_not;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float32, Float64, LazyFrameState, OpIndex, OptionalOpIndex,
    OptionalV, Tuple, Untagged, V, Word32, Word32Pair, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FastApiCallOp, FastApiCallParameters, LoadOpKind, OpEffects,
    SupportedOperations, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducerGraphEmitter;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceChangeContinuation, ReduceConstantContinuation, ReduceConvertUntaggedToJSPrimitiveContinuation,
    ReduceDeoptimizeIfContinuation, ReduceLoadExternalPointerContinuation, ReduceLoadRootRegisterContinuation,
    ReduceLoadTrustedPointerContinuation, ReduceOperation, ReduceOperationWith11Args, ReduceOperationWith2Args,
    ReduceOperationWith2ArgsWord32, ReduceOperationWith4Args, ReduceOperationWith4ArgsWord,
    ReduceOperationWith4ArgsWord32, ReduceOperationWith5Args, ReduceOperationWith5ArgsJsPrimitiveKind,
    ReduceOperationWith5ArgsOpIndexLoadOpKind, ReduceOperation_2, ReduceOverflowCheckedBinopContinuation,
    ReduceStoreContinuation, ReduceTaggedBitcastContinuation, ReduceUnreachableContinuation,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::wasm_call_descriptors::WasmCallDescriptors;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u16;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_2, INLINE_SIZE_8};
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    WasmAllocateJSArrayDescriptor, WasmInt32ToHeapNumberDescriptor, WasmInternalFunctionCreateExternalDescriptor,
    WasmRethrowExplicitContextDescriptor, WasmTaggedNonSmiToInt32Descriptor, WasmTaggedToFloat64Descriptor,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_js_bound_function_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSCallable, JSPrimitive, MaybeObject, Number};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::{
    TRUSTED_POINTER_NULL_TAG, WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
    WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG, WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend, WrapperCompilationInfo};
use crate::src::wasm::stacks::{
    StackMemory, get_buffer_size_and_alignment_for, iterate_wasm_fx_arg_buffer_canonical_value_type,
};
use crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, RefTypeKind, WASM_EXTERN_REF, WASM_SHARED_EXTERN_REF, generic_kind, numeric_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    CWasmEntryParameters, INT31_MAX_VALUE, INT31_MIN_VALUE, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmFunctionData, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmNull, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_subtyping::is_subtype_of;
use crate::src::zone::zone::Zone;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::Word;
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlinedFunctionData {
    pub native_module: *mut NativeModule,
    pub function_index: u32,
    pub js_caller_frame_state: V<EagerFrameState>,
    pub shared_fct_info: Handle<SharedFunctionInfo>,
    pub call_pos: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBodyInliningResult {
    pub success: bool,
    pub result: OptionalV<Any>,
}

impl WasmBodyInliningResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { success: false, result: OptionalV::<Any>::nullopt() } }

    #[inline]
    pub unsafe fn failed() -> Self { Self { success: false, result: OptionalV::<Any>::nullopt() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder<Assembler> {
    pub base: WasmGraphBuilderBase<Assembler>,
    pub is_inlining_into_js: bool,
    pub sig: *const CanonicalSig,
    pub inlined_function_data: optional<WasmInlinedFunctionData>,
}

impl<Assembler: Copy> WasmWrapperTSGraphBuilder<Assembler> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        assembler: *mut Assembler,
        sig: *const CanonicalSig,
        is_inlining_into_js: bool,
        inlined_function_data: optional<WasmInlinedFunctionData>,
    ) {
        *(this as *mut WasmGraphBuilderBase<Assembler>) = WasmGraphBuilderBase::<Assembler>::new(zone, assembler);
        (*this).is_inlining_into_js = is_inlining_into_js;
        (*this).sig = sig;
        (*this).inlined_function_data = inlined_function_data;
    }

    #[inline]
    pub unsafe fn get_target_for_builtin_call(this: *mut Self, builtin: Builtin) -> V<Word64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            RelocatableWasmBuiltinCallTarget + SmiConstant,
    {
        WasmGraphBuilderBase::<Assembler>::get_target_for_builtin_call::<List1>(
            this as *mut WasmGraphBuilderBase<Assembler>,
            builtin,
            StubCallMode::CallBuiltinPointer,
        )
    }

    #[inline]
    pub unsafe fn call_builtin<T: Copy, U: Copy, Descriptor: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<T>,
        args_2: V<U>,
    ) -> OpIndex
    where
        Assembler: GraphZone,
        Descriptor: New,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            RelocatableWasmBuiltinCallTarget + SmiConstant + Call<AnyOrNone>,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            &<Descriptor as New>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            V::<CallTarget>::from_v::<Word64>(call_target),
            initializer_list::of(&[args.base, args_2.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_op_index<Descriptor: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
    ) -> OpIndex
    where
        Assembler: GraphZone,
        Descriptor: New_2,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            RelocatableWasmBuiltinCallTarget + SmiConstant + Call<AnyOrNone>,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            &<Descriptor as New_2>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            V::<CallTarget>::from_v::<Word64>(call_target),
            initializer_list::of(&[args]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_word32(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<Word32>,
    ) -> OpIndex
    where
        Assembler: GraphZone,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            RelocatableWasmBuiltinCallTarget + SmiConstant + Call<AnyOrNone>,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            &WasmInt32ToHeapNumberDescriptor::new() as *const WasmInt32ToHeapNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            V::<CallTarget>::from_v::<Word64>(call_target),
            initializer_list::of(&[args.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    /// Generate a call to the AllocateJSArray builtin.
    #[inline]
    pub unsafe fn build_call_allocate_js_array(
        this: *mut Self,
        array_length: V<Number>,
        context: V<Object>,
    ) -> V<JSArray>
    where
        Assembler: GraphZone,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            RelocatableWasmBuiltinCallTarget + SmiConstant + Call<AnyOrNone>,
    {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V::from_op_index(Self::call_builtin::<Number, Object, WasmAllocateJSArrayDescriptor>(
            this,
            builtin::WasmAllocateJSArray,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            array_length,
            context,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn heap_number_to_float64<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapNumber>,
    ) -> index::V<Float64>
    where
        Assembler: GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Resolve<Word32, u32> + Load,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_field::<
            Float64,
            T,
            EmitProjectionReducer<T>,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::<Object>::from_v::<HeapNumber>(input),
            &AccessBuilder::for_heap_number_value(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    /// range, otherwise falls through.
    #[inline]
    pub unsafe fn canonicalize_heap_number<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        input: index::V<HeapNumber>,
        done: *mut Label<LabelBase<false, Object>>,
    ) where
        Assembler: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        T: Asm_4<Assembler>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: LoadHeapNumberValue
            + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>
            + ReduceIfReachableComparison<index::V<Float64>, FloatRepresentation>
            + Resolve<Float64, f64>
            + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
            + Resolve<Word32, u32>
            + BranchAndBind
            + Goto
            + Branch
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableShift<Word32, index::V<Word32>>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<U>, Y, V>,
    {
        rt::object!(
            Label<LabelBase_2<false>>,
            not_i31 = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, T>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadHeapNumberValue>::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input);
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::truncate_float64_to_int32_overflow_undefined_2::<U, EmitProjectionReducer<U>, Y, V>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Float64, f64>::from_v(float_value));
        let is_integral =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::float64_equal(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ConstOrV::<Float64, f64>::from_v(float_value),
                ConstOrV::<Float64, f64>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                >::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                )),
            );
        goto_if_not!(this, ConditionWithHint::new(is_integral, BranchHint::None), not_i31);
        // Check if value is -0.
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(int_value), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Float64, f64>::from_v(float_value))), ConstOrV::<Word32, u32>::new(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(is_minus_zero, BranchHint::None), not_i31, rt::zeroed!(tuple_0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tag_smi::<U, EmitProjectionReducer<U>, V, W, X, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(int_value))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // Check i31 range.
        goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::new(INT31_MIN_VALUE as u32), ConstOrV::<Word32, u32>::from_v(int_value)), BranchHint::None), not_i31);
        goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(int_value), ConstOrV::<Word32, u32>::new(INT31_MAX_VALUE as u32)), BranchHint::None), not_i31);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            (),
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<index::V<Smi>, Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::tag_smi::<
                U,
                EmitProjectionReducer<U>,
                V,
                W,
                X,
                Y,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ConstOrV::<Word32, u32>::from_v(int_value),
            )),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            not_i31,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// If the object is shared, jumps to `done` with `input`, otherwise falls back
    /// to `fallback`.
    #[inline]
    pub unsafe fn ensure_object_sharedness<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapObject>,
        done: *mut Label<LabelBase<false, Object>>,
        fallback: *mut Label<LabelBase_2<false>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
            + Resolve<Word64, usize>
            + BranchAndBind
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Load
            + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
            + Goto,
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock,
        EmitProjectionReducer<T>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<T>, X, U>,
    {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_tagged_to_word_ptr::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_v::<HeapObject>(input))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            (),
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(lower32),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::word32_constant::<T, EmitProjectionReducer<T>, X, U>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32,
                    )),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(input),
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_page_flags::<
            T,
            EmitProjectionReducer<T>,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            input,
        );
        let page_flags =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ConstOrV::<Word64, usize>::from_v(flags),
                ConstOrV::<Word64, usize>::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
            );
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(page_flags),
                    ConstOrV::<Word64, usize>::new(0),
                ),
                BranchHint::False,
            ),
            fallback,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            (),
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(input),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Checks that the object is shared or not according to `type`. If not, jumps
    /// to `type_error`. Assumes the object cannot be allocated in read-only space.
    #[inline]
    pub unsafe fn check_wasm_object_sharedness<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapObject>,
        type_: CanonicalValueType,
        type_error: *mut Label<LabelBase_2<false>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Resolve<Word64, usize>
            + Load
            + BranchAndBind
            + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock + Data,
        EmitProjectionReducer<T>:
            ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>,
    {
        if V8_FLAGS.wasm_shared.to_bool() {
            let flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_page_flags::<
                    T,
                    EmitProjectionReducer<T>,
                    U,
                    V,
                    W,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    input,
                );
            let page_flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(flags),
                    ConstOrV::<Word64, usize>::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
                );
            if *SharedFlag::to_bool(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
            } else {
                goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), type_error);
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(<Assembler as Data>::data(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )))
            .is_null()
            {}
        }
    }

    #[inline]
    pub unsafe fn unwrap_custom_map(this: *mut Self, wrapper: V<Object>) -> V<WasmCustomMap>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: Load,
    {
        let custom_map = V::<WasmCustomMap>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            wrapper.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMapWrapper, wrapped) as i32,
        ));
        custom_map
    }

    #[cfg(not(feature = "libv8.so"))]
    /// {input} must already be non-i31.
    #[inline]
    pub unsafe fn build_check_indexed_struct_or_array<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        mut input: index::V<Object>,
        type_: CanonicalValueType,
        done: *mut Label<LabelBase<false, Object>>,
        type_error: *mut Label<LabelBase_2<false>>,
    ) where
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock + Data,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: BranchAndBind
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + LoadInstanceTypeField
            + LoadMapField
            + HeapConstant<WeakFixedArray>
            + LoadRootRegister
            + ReduceIfReachableShift<Word, index::V<Word>>
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Resolve<Word64, usize>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + Goto
            + ReduceIfReachableShift<Word32, index::V<Word32>>
            + Load,
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<T>, X, U>,
    {
        let type_canonicalizer = get_type_canonicalizer();
        let is_descriptor = V8_FLAGS.wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::has_instance_type(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>
                        )),
                        input,
                        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                        SharedFlag::new(false)
                    ),
                    BranchHint::None
                ),
                type_error
            );
            input = index::V::<Object>::from_v::<WasmCustomMap>(Self::unwrap_custom_map(this, input));
        }
        let object_map = Self::load_map(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<
                WeakFixedArray,
                { RootIndex::WasmCanonicalRtts as u16 },
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )));
        let cached_map = index::V::<Object>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load_field::<Any, T, EmitProjectionReducer<T>, U, V, W, X>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::<Object>::from_v::<WeakFixedArray>(canonical_rtts),
            &AccessBuilder::for_weak_fixed_array_slot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_word_ptr_to_tagged_map::<T, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_tagged_to_word_ptr::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), cached_map)), ConstOrV::<Word64, usize>::new(!WEAK_HEAP_OBJECT_MASK))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            (),
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<MaybeObject>::from_v::<Map>(object_map),
                    index::V::<MaybeObject>::from_v::<Map>(supertype_rtt),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<Object>>::from_u(input),
        );
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
            return;
        }
        if !is_descriptor {
            let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), object_map);
            let expected_instance_type: InstanceType = match type_.base.ref_type_kind() {
                RefTypeKind::Struct => instance_types::WASM_STRUCT_TYPE,
                RefTypeKind::Array => instance_types::WASM_ARRAY_TYPE,
                RefTypeKind::Cont | RefTypeKind::Function | RefTypeKind::Other => unreachable!(),
            };
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>
                        )),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(expected_instance_type as u32)
                    ),
                    BranchHint::None
                ),
                type_error
            );
        }
        let rtt_depth = TypeCanonicalizer::get_subtyping_depth_slow(type_canonicalizer, type_.ref_index());
        let type_info =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_wasm_type_info(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                object_map,
            );
        if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
            let supertypes_length =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::untag_smi_smi_2::<
                    T,
                    EmitProjectionReducer<T>,
                    U,
                    V,
                    W,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<Smi>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::load(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>
                        )),
                        ConstOrV::<Word32, u32>::new(rtt_depth as u32),
                        ConstOrV::<Word32, u32>::from_v(supertypes_length)
                    ),
                    BranchHint::None
                ),
                type_error
            );
        }
        let maybe_match = index::V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            type_info.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            WasmTypeInfo::SUPERTYPES_OFFSET + TAGGED_SIZE * rtt_depth as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            (),
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<MaybeObject>::from_v::<Object>(maybe_match),
                    index::V::<MaybeObject>::from_v::<Map>(supertype_rtt),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<Object>>::from_u(input),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            type_error,
            rt::zeroed!(tuple_0),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn build_change_tagged_to_float32<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        value: index::V<Object>,
        context: index::V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> index::V<Float32>
    where
        ScopedVar<Float32, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + Data + OutputGraph + GraphZone + CurrentBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Float32, f32>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + Resolve<Word32, u32>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + LoadMapField
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Map>
                + LoadRootRegister
                + ReduceIfReachableChange<Float64, FloatRepresentation, FloatRepresentation, index::V<Float64>>
                + Resolve<Float64, f64>
                + ReduceIfReachableShift<Word, index::V<Word>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + Load,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith5Args<
                index::V<Word32>,
                WordRepresentation,
                FloatRepresentation,
                ReduceChangeContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2Args<usize, ReduceConstantContinuation<U>, Y, V>,
    {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float32, Assembler>, result = ScopedVar::<Float32, Assembler>::construct_const_or_v::<f32, T>(this, ConstOrV::<Float32, f32>::from_v(index::V::<Float32>::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                        result as *mut Var<Float32, Assembler>,
                        ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                        >::change_int32_to_float32::<
                            U,
                            EmitProjectionReducer<U>,
                            V,
                            W,
                            X,
                            Y,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                this as *mut WasmGraphBuilderBase<Assembler>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                            >::untag_smi_smi_2::<U, EmitProjectionReducer<U>, V, W, X, Y>(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                )),
                                index::V::<Smi>::cast::<Object>(value),
                            )),
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_heap_number_map_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_v::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::deoptimize_if_not_deoptimize_reason::<U, EmitProjectionReducer<U>, V, W, X, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                            result as *mut Var<Float32, Assembler>,
                            ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                            >::truncate_float64_to_float32(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                )),
                                ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<U, V, W, X, Y>(
                                    this,
                                    index::V::<HeapNumber>::cast::<Object>(value),
                                )),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room::<
                                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>,
                            >();
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        ConditionWithHint::new(is_heap_number, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                                        result as *mut Var<Float32, Assembler>,
                                        ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                        >::truncate_float64_to_float32(
                                            rt::base_after::<AssemblerData, _, _>(
                                                WasmGraphBuilderBase::<Assembler>::asm(
                                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                                ),
                                            ),
                                            ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                                                U,
                                                V,
                                                W,
                                                X,
                                                Y,
                                            >(
                                                this,
                                                index::V::<HeapNumber>::cast::<Object>(value),
                                            )),
                                        )),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float32, Assembler>::assign::<ConstOrV<Float32, f32>, T, List1>(
                                        result as *mut Var<Float32, Assembler>,
                                        ConstOrV::<Float32, f32>::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                        >::truncate_float64_to_float32(
                                            rt::base_after::<AssemblerData, _, _>(
                                                WasmGraphBuilderBase::<Assembler>::asm(
                                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                                ),
                                            ),
                                            ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<
                                                Object,
                                                Context,
                                                WasmTaggedToFloat64Descriptor,
                                            >(
                                                this,
                                                builtin::WasmTaggedToFloat64,
                                                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                    OperatorProperty::NoProperties,
                                                ),
                                                value,
                                                context,
                                            )),
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Float32, Assembler>::to_float32_v::<T>(result as *const Var<Float32, Assembler>)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn build_change_tagged_to_float64<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        value: index::V<Object>,
        context: index::V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> index::V<Float64>
    where
        ScopedVar<Float64, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + Data + OutputGraph + GraphZone + CurrentBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Float64, f64>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + Resolve<Word32, u32>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + LoadMapField
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Map>
                + LoadRootRegister
                + ReduceIfReachableShift<Word, index::V<Word>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + Load,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            >,
    {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float64, Assembler>, result = ScopedVar::<Float64, Assembler>::construct_const_or_v::<f64, T>(this, ConstOrV::<Float64, f64>::from_v(index::V::<Float64>::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                        result as *mut Var<Float64, Assembler>,
                        ConstOrV::<Float64, f64>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                        >::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                this as *mut WasmGraphBuilderBase<Assembler>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                            >::untag_smi_smi_2::<U, EmitProjectionReducer<U>, V, W, X, Y>(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                    this as *mut WasmGraphBuilderBase<Assembler>,
                                )),
                                index::V::<Smi>::cast::<Object>(value),
                            )),
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_heap_number_map_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_v::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::deoptimize_if_not_deoptimize_reason::<U, EmitProjectionReducer<U>, V, W, X, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                            result as *mut Var<Float64, Assembler>,
                            ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<U, V, W, X, Y>(
                                this,
                                index::V::<HeapNumber>::cast::<Object>(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room::<
                                ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>,
                            >();
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        ConditionWithHint::new(is_heap_number, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                                        result as *mut Var<Float64, Assembler>,
                                        ConstOrV::<Float64, f64>::from_v(
                                            Self::heap_number_to_float64::<U, V, W, X, Y>(
                                                this,
                                                index::V::<HeapNumber>::cast::<Object>(value),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                    >::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                            this as *mut WasmGraphBuilderBase<Assembler>,
                                        )),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var::<Float64, Assembler>::assign::<ConstOrV<Float64, f64>, T, List1>(
                                        result as *mut Var<Float64, Assembler>,
                                        ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<
                                            Object,
                                            Context,
                                            WasmTaggedToFloat64Descriptor,
                                        >(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                OperatorProperty::NoProperties,
                                            ),
                                            value,
                                            context,
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Float64, Assembler>::to_float64_v::<T>(result as *const Var<Float64, Assembler>)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_int32<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        value: index::V<Object>,
        context: index::V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> index::V<Word32>
    where
        ScopedVar<Word32, Assembler>: rt::Destroy,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            TruncateJsPrimitiveToWord32OrDeopt
                + Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + GraphZone + CurrentBlock,
        EmitProjectionReducer<U>:
            ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>,
    {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        if (*this).is_inlining_into_js {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as TruncateJsPrimitiveToWord32OrDeopt>::truncate_js_primitive_to_word32_or_deopt(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<JSPrimitive>::cast::<Object>(value), caller_frame_state.value(), ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, FeedbackSource::new());
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::object!(ScopedVar<Word32, Assembler>, result = ScopedVar::<Word32, Assembler>::construct_const_or_v::<WasmWrapperTSGraphBuilder<Assembler>, u32, T, List1>(this, ConstOrV::<Word32, u32>::from_v(index::V::<Word32>::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Word32, Assembler>::assign::<ConstOrV<Word32, u32>, T, List1>(
                        result as *mut Var<Word32, Assembler>,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                        >::untag_smi_smi_2::<U, EmitProjectionReducer<U>, V, W, X, Y>(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                this as *mut WasmGraphBuilderBase<Assembler>,
                            )),
                            index::V::<Smi>::cast::<Object>(value),
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Word32, Assembler>::assign::<ConstOrV<Word32, u32>, T, List1>(
                        result as *mut Var<Word32, Assembler>,
                        ConstOrV::<Word32, u32>::from_op_index(Self::call_builtin::<
                            Object,
                            Context,
                            WasmTaggedNonSmiToInt32Descriptor,
                        >(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Word32, Assembler>::to_word32_v::<T>(result as *const Var<Word32, Assembler>)
    }

    #[inline]
    pub unsafe fn get_bigint_to_i64_call_descriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        WasmCallDescriptors::get_bigint_to_i64_descriptor(
            WasmEngine::call_descriptors(get_wasm_engine()),
            needs_frame_state,
        )
    }

    #[inline]
    pub unsafe fn build_change_bigint_to_int64<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<Object>,
        context: index::V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OpIndex
    where
        Assembler: GeneratingUnreachableOperations + OutputGraph + GraphZone,
        EmitProjectionReducer<T>: ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ObjectIs + RelocatableWasmBuiltinCallTarget + SmiConstant + Call<AnyOrNone>,
    {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.base.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::deoptimize_if_not_deoptimize_reason::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::object_is_bigint(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input), caller_frame_state.value(), DeoptimizeReason::NotABigInt, &FeedbackSource::new());
        }
        let target: OpIndex = if is64() {
            Self::get_target_for_builtin_call(this, builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            Self::get_target_for_builtin_call(this, builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::get_bigint_to_i64_call_descriptor(this, /* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            if caller_frame_state.base.base.valid() { CanThrow::new(false) } else { CanThrow::new(true) },
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as Call<AnyOrNone>>::call(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::<CallTarget>::from_op_index(target),
            OptionalV::<LazyFrameState>::new(),
            vector_of_array_ref::<OpIndex, 2>(&raw mut call_args).to_op_index_vector(),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Converts a JS value to the appropriate Wasm value.
    /// If {caller_frame_state} is valid (i.e., when inlining JS-to-Wasm wrappers):
    /// - For i32/f32/f64: Eager deopt guard ensures the value is Smi or
    ///   HeapNumber, making the conversion trivially inlineable without calling
    ///   any builtin. (crbug.com/493307329)
    /// - For BigInt->i64: Eager deopt guard ensures the value is a BigInt,
    ///   preventing ToBigInt from running user JS (valueOf). Once the guard
    ///   passes, the BigIntToI64 builtin cannot throw (ToBigInt short-circuits
    ///   for BigInt inputs, and the conversion is modular truncation).
    ///   (crbug.com/498709150)
    #[inline]
    pub unsafe fn from_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        input: index::V<Object>,
        context: index::V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex
    where
        ScopedVar<Word32, Assembler>: rt::Destroy,
        ScopedVar<Float32, Assembler>: rt::Destroy,
        ScopedVar<Float64, Assembler>: rt::Destroy,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            TruncateJsPrimitiveToWord32OrDeopt
                + Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + ReduceIfReachableShift<Word32, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + ObjectIs
                + Resolve<Float32, f32>
                + LoadMapField
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Map>
                + LoadRootRegister
                + ReduceIfReachableChange<Float64, FloatRepresentation, FloatRepresentation, index::V<Float64>>
                + Resolve<Float64, f64>
                + ReduceIfReachableShift<Word, index::V<Word>>
                + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
                + Word32Constant
                + BranchAndBind
                + HeapConstant<Null>
                + HeapConstant<WasmNull>
                + LoadInstanceTypeField
                + HeapConstant<WeakFixedArray>
                + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
                + Resolve<Word64, usize>
                + LoadHeapNumberValue
                + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>
                + ReduceIfReachableComparison<index::V<Float64>, FloatRepresentation>
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
                + Load
                + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
                + PhiOpIndex<(), (), ()>,
        Assembler: GeneratingUnreachableOperations
            + Bind
            + NewBlock
            + GraphZone
            + CurrentBlock
            + OutputGraph
            + Data
            + PhaseZone,
        EmitProjectionReducer<U>: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith4ArgsWord32<
                index::V<Word32>,
                index::V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<U>, V, W, Y, (), ()>
            + ReduceOperation<ReduceLoadRootRegisterContinuation<U>, V, W, X, Y, (), ()>
            + ReduceOperationWith5Args<
                index::V<Word32>,
                WordRepresentation,
                FloatRepresentation,
                ReduceChangeContinuation<U>,
                V,
                W,
                X,
                Y,
                (),
                (),
            > + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<U>, Y, V>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<U>, Y, V>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<U>, Y, V>,
        Z: Asm_4<Assembler>,
        RequiredOptimizationReducer<T>: ReducePhi<(), ()>,
    {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_int32::<T, U, V, W, X, Y>(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(Self::build_change_bigint_to_int64::<U, V, W, X, Y>(
                        this,
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float32::<T, U, V, W, X, Y>(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float64::<T, U, V, W, X, Y>(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, can_inline_js_to_wasm_call() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If can_inline_js_to_wasm_call() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        if WASM_EXTERN_REF.base.eq_canonical_value_type(type_) {
            return OptionalOpIndex::from_op_index(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
        if type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::EXTERN => {
                    want_extern = true;
                }
                generic_kind::STRING => {
                    want_string = true;
                }
                generic_kind::STRUCT => {
                    want_struct = true;
                }
                generic_kind::ARRAY => {
                    want_array = true;
                }
                generic_kind::I31 => {
                    want_i31 = true;
                }
                generic_kind::EQ => {
                    want_eq = true;
                }
                generic_kind::ANY => {
                    want_any = true;
                }
                generic_kind::NO_EXTERN | generic_kind::NO_FUNC | generic_kind::NONE => {
                    want_none = true;
                }
                generic_kind::FUNC => {
                    want_func = true;
                }
                generic_kind::VOID
                | generic_kind::TOP
                | generic_kind::BOTTOM
                | generic_kind::EXTERN_STRING
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::NO_CONT
                | generic_kind::CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE
                | generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER => {
                    // If this is reached, then is_js_compatible_signature() is too
                    // permissive.
                    unreachable!();
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::WasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.base.has_index()
                && ((!matches!(type_.base.ref_type_kind(), RefTypeKind::Struct)
                    && !matches!(type_.base.ref_type_kind(), RefTypeKind::Array))
                    || TypeCanonicalizer::has_descriptor(get_type_canonicalizer(), type_.ref_index())))
        {
            let mut t = rt::room!([OpIndex; 2]);
            *(&raw mut t as *mut OpIndex) = input.base;
            *(&raw mut t as *mut OpIndex).add(1) = <AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            > as SmiConstant>::smi_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                Smi::from_int(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t);
            return OptionalOpIndex::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::wasm_call_runtime::<U, V, W, X, Y>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                FunctionId::WasmJSToWasmObject,
                inputs,
                context,
                CanThrow::new(true),
            ));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            type_error = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_smi = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_heap_number = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            unwrap_custom_map = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            check_sharedness = Label::<LabelBase<false, HeapObject>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    if want_extern {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u(input));
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u(input));
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, rt::zeroed!(tuple_0));
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v::<Object>(input), index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Null, { RootIndex::NullValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u(if type_.base.use_wasm_null() { index::V::<Object>::from_v::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)))) } else { input }));
        } else if want_any || want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v::<Object>(input), index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Null, { RootIndex::NullValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::False), type_error, rt::zeroed!(tuple_0));
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
        } else if want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, HeapObject>,
                *const TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                check_sharedness,
                &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)),
            );
        } else if type_.base.has_index() {
            Self::build_check_indexed_struct_or_array::<U, V, W, X, Y>(this, input, type_, done, type_error);
        } else {
            let map = Self::load_map(this, input);
            let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), map);
            if want_string {
                let is_str =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(is_str, BranchHint::True), done, &TupleV::<index::V<Object>>::from_u(input));
            }
            if want_struct || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_STRUCT_TYPE as u32)), BranchHint::None), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            }
            if want_array || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_ARRAY_TYPE as u32)), BranchHint::None), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::HEAP_NUMBER_TYPE as u32)), BranchHint::None), process_heap_number, rt::zeroed!(tuple_0));
            }
            if V8_FLAGS.wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)), BranchHint::None), unwrap_custom_map, rt::zeroed!(tuple_0));
            }
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, rt::zeroed!(tuple_0));
            }
        }
        let is_bound_698 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), process_heap_number, SourceLocation::current_if_debug()).parts().0;
        if is_bound_698 {
            Self::canonicalize_heap_number::<Z, U, V, W, X, Y>(
                this,
                index::V::<HeapNumber>::cast::<Object>(input),
                done,
            );
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, HeapObject>, *const TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, TupleV<index::V<HeapObject>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), check_sharedness, &TupleV::<index::V<HeapObject>>::from_u(index::V::<HeapObject>::cast::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, rt::zeroed!(tuple_0));
            }
        }
        let is_bound_707 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), unwrap_custom_map, SourceLocation::current_if_debug()).parts().0;
        if is_bound_707 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, HeapObject>,
                *const TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                TupleV<index::V<HeapObject>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                check_sharedness,
                &TupleV::<index::V<HeapObject>>::from_u_2::<index::V<WasmCustomMap>, WasmCustomMap>(
                    Self::unwrap_custom_map(this, input),
                ),
            );
        }
        let (is_bound_711, heap_obj) = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase<false, HeapObject>, TupleBoolV<index::V<HeapObject>>, List1, T>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), check_sharedness, SourceLocation::current_if_debug()).parts();
        if is_bound_711 {
            if want_any || want_extern {
                if V8_FLAGS.wasm_shared.to_bool() && *SharedFlag::to_bool(&type_.base.is_shared()) {
                    Self::ensure_object_sharedness::<U, V, W, X, Y>(this, heap_obj, done, runtime);
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(heap_obj));
                }
            } else {
                Self::check_wasm_object_sharedness::<U, V, W, X, Y>(this, heap_obj, type_, type_error);
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(heap_obj));
            }
        }
        let is_bound_724 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), runtime, SourceLocation::current_if_debug()).parts().0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *(&raw mut t_2 as *mut OpIndex) = input.base;
            *(&raw mut t_2 as *mut OpIndex).add(1) = <AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            > as SmiConstant>::smi_constant(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                Smi::from_int(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t_2);
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                done,
                &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                >::wasm_call_runtime::<U, V, W, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    FunctionId::WasmJSToWasmObject,
                    inputs,
                    context,
                    CanThrow::new(true),
                )),
            );
        }
        let is_bound_733 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), type_error, SourceLocation::current_if_debug()).parts().0;
        if is_bound_733 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::wasm_call_runtime::<
                U,
                V,
                W,
                X,
                Y,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                context,
                CanThrow::new(true),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::unreachable::<
                U,
                EmitProjectionReducer<U>,
                V,
                W,
                Y,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )));
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase<false, Object>, TupleBoolV<index::V<Object>>, List1, ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, SourceLocation::current_if_debug()).parts().1;
        OptionalOpIndex::from_op_index(result.base)
    }

    #[inline]
    pub unsafe fn load_map(this: *mut Self, object: V<Object>) -> V<Map>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: LoadMapField,
    {
        // TODO(thibaudm): Handle map packing.
        let map_word = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadMapField>::load_map_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), object, SharedFlag::new(false));
        map_word
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn load_shared_function_info<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        js_function: index::V<Object>,
    ) -> index::V<SharedFunctionInfo>
    where
        Assembler: GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsWord32<
                index::V<Word32>,
                ExternalPointerTag,
                ReduceLoadExternalPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Resolve<Word32, u32> + Load,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_field::<
            SharedFunctionInfo,
            T,
            EmitProjectionReducer<T>,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            js_function,
            &AccessBuilder::for_js_function_shared_function_info(),
        )
    }

    pub unsafe fn build_change_int32_to_number<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        value: index::V<Word32>,
    ) -> index::V<Number>
    where
        ScopedVar<Number, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + ReduceProjection + Bind + NewBlock + GraphZone + CurrentBlock,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsJsPrimitiveKind<
                index::V<Untagged>,
                ReduceConvertUntaggedToJSPrimitiveContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4ArgsWord<index::V<Word32>, ReduceOverflowCheckedBinopContinuation<T>, X, U>
            + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>,
    {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::convert_int32_to_number::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value);
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_add_check_overflow_3::<T, EmitProjectionReducer<T>, X, U>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(value), ConstOrV::<Word32, u32>::from_v(value));
        let ovf = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::projection::<
            Word32Pair,
            1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            add,
        );
        rt::object!(ScopedVar<Number, Assembler>, result = ScopedVar::<Number, Assembler>::construct_v::<Y>(this, index::V::<Number>::from_op_index(OpIndex::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(ovf, BranchHint::False), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    Var::<Number, Assembler>::assign::<index::V<Number>, Y, List1>(result as *mut Var<Number, Assembler>, index::V::<Number>::from_v::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_word32_to_smi_word32_2::<T, EmitProjectionReducer<T>, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::projection::<Word32Pair, 0>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), add))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    Var::<Number, Assembler>::assign::<index::V<Number>, Y, List1>(
                        result as *mut Var<Number, Assembler>,
                        index::V::<Number>::from_op_index(Self::call_builtin_word32(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Number, Assembler>::to_number_v::<Y>(result as *const Var<Number, Assembler>)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn build_to_js_function_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        ret_: index::V<WasmFuncRef>,
        context: index::V<Context>,
    ) -> index::V<Object>
    where
        ScopedVar<Object, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations + Bind + NewBlock + Data + GraphZone + CurrentBlock,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<T>, X, U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Goto
                + Branch
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<Undefined>
                + LoadRootRegister
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + Load,
    {
        let internal =
            WasmGraphBuilderBase::<Assembler>::load_internal_function_from_func_ref::<
                List1,
                T,
                U,
                V,
                W,
                X,
                T,
                EmitProjectionReducer<T>,
            >(this as *mut WasmGraphBuilderBase<Assembler>, ret_, LoadOpKind::tagged_base().immutable());
        let maybe_external = index::V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            internal.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmInternalFunction, external) as i32,
        ));
        rt::object!(ScopedVar<Object, Assembler>, result = ScopedVar::<Object, Assembler>::construct_v::<Y>(this, index::V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v::<Object>(maybe_external), index::V::<MaybeObject>::from_v::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                        result as *mut Var<Object, Assembler>,
                        index::V::<Object>::from_op_index(Self::call_builtin::<
                            WasmInternalFunction,
                            Context,
                            WasmInternalFunctionCreateExternalDescriptor,
                        >(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                        result as *mut Var<Object, Assembler>,
                        maybe_external,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, Assembler>::to_object_v_2::<Y>(result as *const Var<Object, Assembler>)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn to_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ret_: OpIndex,
        type_: CanonicalValueType,
        context: index::V<Context>,
    ) -> index::V<Object>
    where
        ScopedVar<Number, Assembler>: rt::Destroy,
        ScopedVar<Object, Assembler>: rt::Destroy,
        Assembler: GeneratingUnreachableOperations
            + ReduceProjection
            + Bind
            + NewBlock
            + GraphZone
            + CurrentBlock
            + Data
            + PhaseZone,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsJsPrimitiveKind<
                index::V<Untagged>,
                ReduceConvertUntaggedToJSPrimitiveContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4ArgsWord<index::V<Word32>, ReduceOverflowCheckedBinopContinuation<T>, X, U>
            + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperation<ReduceLoadRootRegisterContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<T>, X, U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<WasmNull>
                + LoadRootRegister
                + HeapConstant<Null>
                + HeapConstant<Undefined>
                + BranchAndBind
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + LoadInstanceTypeField
                + LoadMapField
                + Word32Constant
                + Load
                + PhiOpIndex<(), (), ()>,
        Z: Asm_4<Assembler>,
    {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return index::V::<Object>::from_v::<Number>(
                        Self::build_change_int32_to_number::<T, U, V, W, X, Y>(
                            this,
                            index::V::<Word32>::from_op_index(ret_),
                        ),
                    );
                }
                numeric_kind::I64 => {
                    return index::V::<Object>::from_v::<BigInt>(
                        WasmGraphBuilderBase::<Assembler>::build_change_int64_to_bigint::<List1>(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                            index::V::<Word64>::from_op_index(ret_),
                            StubCallMode::CallBuiltinPointer,
                        ),
                    );
                }
                numeric_kind::F32 => {
                    return index::V::<Object>::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat32ToNumberDescriptor,
                    >(
                        this,
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return index::V::<Object>::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat64ToTaggedDescriptor,
                    >(
                        this,
                        builtin::WasmFloat64ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        if matches!(type_.base.ref_type_kind(), RefTypeKind::Function) {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                rt::object!(ScopedVar<Object, Assembler>, result = ScopedVar::<Object, Assembler>::construct_v::<Y>(this, index::V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state = rt::room::<
                        ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>,
                    >();
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_op_index(ret_), index::V::<MaybeObject>::from_v::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                                result as *mut Var<Object, Assembler>,
                                index::V::<Object>::from_v::<Null>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                                        this as *mut WasmGraphBuilderBase<Assembler>,
                                    )),
                                )),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler>::assign::<index::V<Object>, Y, List1>(
                                result as *mut Var<Object, Assembler>,
                                Self::build_to_js_function_ref::<T, U, V, W, X, Y>(
                                    this,
                                    index::V::<WasmFuncRef>::cast_op_index(ret_),
                                    context,
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return Var::<Object, Assembler>::to_object_v_2::<Y>(result as *const Var<Object, Assembler>);
            } else {
                // Non-nullable funcref.
                return Self::build_to_js_function_ref::<T, U, V, W, X, Y>(
                    this,
                    index::V::<WasmFuncRef>::cast_op_index(ret_),
                    context,
                );
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return index::V::from_v::<Null>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
            ));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<Assembler, Z>(
                WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let is_abs = type_.base.is_abstract_ref();
        let is_any = is_abs && type_.base.generic_kind() == generic_kind::ANY;
        let is_eq = is_abs && type_.base.generic_kind() == generic_kind::EQ;
        let is_i31 = is_abs && type_.base.generic_kind() == generic_kind::I31;
        let is_struct = is_abs && type_.base.generic_kind() == generic_kind::STRUCT;
        let is_extern = is_abs && type_.base.generic_kind() == generic_kind::EXTERN;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = is_subtype_of(type_, WASM_SHARED_EXTERN_REF.base.to_canonical_value_type())
            || (*SharedFlag::to_bool(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(get_type_canonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::is_smi(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_op_index(ret_)), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(ret_));
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_op_index(ret_), index::V::<MaybeObject>::from_v::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>))))), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u_2::<index::V<Null>, Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<Null, { RootIndex::NullValue as u16 }>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)))));
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadMapField>::load_map_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<Object>::from_op_index(ret_), SharedFlag::new(false)));
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    > as Word32Constant>::word32_constant(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        instance_types::FIRST_NONSTRING_TYPE as i32,
                    )),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(is_string, BranchHint::None), runtime, rt::zeroed!(tuple_0));
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if V8_FLAGS.wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if_not::<LabelBase<false, Object>, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), BranchHint::None), done, &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = index::V::<HeapObject>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                ret_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::<MaybeObject>::from_v::<HeapObject>(maybe_wrapper),
                    index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                    )),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(no_wrapper, BranchHint::False), runtime, rt::zeroed!(tuple_0));
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                done,
                &TupleV::<index::V<Object>>::from_u_2::<index::V<HeapObject>, HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                TupleV<index::V<Object>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                done,
                &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(ret_),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            TupleV<index::V<Object>>,
            (),
            (),
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            done,
            &TupleV::<index::V<Object>>::from_u_2::<OpIndex, OpIndex>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::wasm_call_runtime::<T, U, V, W, X>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                <Assembler as PhaseZone>::phase_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                FunctionId::WasmWasmToJSObject,
                initializer_list::of(&[ret_]),
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                ),
                CanThrow::new(true),
            )),
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind::<LabelBase<false, Object>, TupleBoolV<index::V<Object>>, List1, ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    pub unsafe fn build_call_wasm_from_wrapper(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V<Word32>,
        args: Vector<OpIndex>,
        returns: Vector<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) where
        Assembler: GraphZone + GeneratingUnreachableOperations + ReduceProjection,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: Call<AnyOrNone>,
    {
        let needs_frame_state = frame_state.base.base.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from AssembleOutputGraphCheckException, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                needs_frame_state,
            ),
            CanThrow::new(true),
            lazy_deopt_on_throw,
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as Call<
            AnyOrNone,
        >>::call(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            V::<CallTarget>::from_v::<Word32>(callee),
            frame_state,
            vector_of_2::<Vector<OpIndex>, Vector<OpIndex>, *mut OpIndex, Vector<OpIndex>>(args).to_op_index_vector(),
            descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1 {
            *returns.index(0) = call;
        } else if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) > 1 {
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>)
            {
                let type_ = Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    i as usize,
                );
                *returns.index(i as usize) =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::projection_any(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        V::<Any>::from_op_index(call),
                        i as u16,
                        WasmGraphBuilderBase::<Assembler>::representation_for(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                            type_.base,
                        ),
                    )
                    .base;
                i = i.wrapping_add(1);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn convert_wasm_results_to_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        returns: Vector<OpIndex>,
        js_context: index::V<Context>,
    ) -> index::V<Object>
    where
        ScopedVar<Number, Assembler>: rt::Destroy,
        ScopedVar<Object, Assembler>: rt::Destroy,
        Assembler: Data
            + GeneratingUnreachableOperations
            + ReduceProjection
            + Bind
            + NewBlock
            + GraphZone
            + CurrentBlock
            + PhaseZone,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            HeapConstant<Undefined>
                + LoadRootRegister
                + Resolve<Word32, u32>
                + Goto
                + Branch
                + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
                + RelocatableWasmBuiltinCallTarget
                + SmiConstant
                + Call<AnyOrNone>
                + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
                + HeapConstant<WasmNull>
                + HeapConstant<Null>
                + BranchAndBind
                + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
                + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
                + LoadInstanceTypeField
                + LoadMapField
                + Word32Constant
                + Load
                + PhiOpIndex<(), (), ()>,
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsJsPrimitiveKind<
                index::V<Untagged>,
                ReduceConvertUntaggedToJSPrimitiveContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperationWith4ArgsWord<index::V<Word32>, ReduceOverflowCheckedBinopContinuation<T>, X, U>
            + ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<T>,
                U,
                V,
                W,
                X,
                (),
                (),
            > + ReduceOperation<ReduceLoadRootRegisterContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith11Args<ReduceStoreContinuation<T>, U, V, W, X, (), ()>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<T>, X, U>,
        Z: Asm_4<Assembler>,
    {
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            index::V::<Object>::from_v::<Undefined>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
            ))
        } else if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            == 1
        {
            Self::to_js::<T, U, V, W, X, Y, Z>(
                this,
                *returns.index(0),
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            let return_count =
                Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
                    as i32;
            let size = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as SmiConstant>::smi_constant(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), Smi::from_int(return_count));
            let jsval = index::V::<Object>::from_v::<JSArray>(Self::build_call_allocate_js_array(
                this,
                index::V::<Number>::from_v::<Smi>(size),
                index::V::<Object>::from_v::<Context>(js_context),
            ));
            let fixed_array = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                jsval.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(JSObject, elements) as i32,
            ));
            for i in 0..return_count {
                let value = Self::to_js::<T, U, V, W, X, Y, Z>(
                    this,
                    *returns.index(i as usize),
                    Signature::<CanonicalValueType>::get_return(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::store_fixed_array_element_i32::<T, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<Assembler>::asm(this as *mut WasmGraphBuilderBase<Assembler>)), fixed_array, i, value, WriteBarrierKind::FullWriteBarrier, false);
            }
            jsval
        }
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> {
    #[inline]
    pub unsafe fn call_builtin_assembler(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
        args_2: V<Smi>,
        args_3: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            &IterableToFixedArrayForWasmDescriptor::new() as *const IterableToFixedArrayForWasmDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                CanThrow::new(false)
            } else {
                CanThrow::new(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::<CallTarget>::from_v::<Word64>(call_target),
            initializer_list::of(&[args, args_2.base, args_3.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn add_argument_nodes(
        this: *mut Self,
        args: Vector<OpIndex>,
        mut pos: i32,
        wasm_params: *mut SmallVector<OpIndex, 16>,
        sig: *const CanonicalSig,
        context: V<Context>,
    ) -> i32 {
        // Convert wasm numbers to JS values.
        let mut i: usize = 0;
        while i < <SmallVector<OpIndex, 16>>::size(wasm_params) {
            *args.index(pos as usize) = Self::to_js::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                SelectLoweringReducerGraphEmitter,
            >(
                this,
                *<SmallVector<OpIndex, 16>>::index_mut(wasm_params, i),
                Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i),
                context,
            )
            .base;
            pos = pos.wrapping_add(1);
            i += 1;
        }
        pos
    }

    #[inline]
    pub unsafe fn build_receiver_node(
        this: *mut Self,
        callable_node: V<JSFunction>,
        callee_context: V<Context>,
        undefined_node: V<Undefined>,
    ) -> V<Object> {
        // Check function strict bit.
        let shared_function_info = Self::load_shared_function_info::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(this, V::<Object>::from_v::<JSFunction>(callable_node));
        let flags = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            shared_function_info.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let strict_check = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConstOrV::<Word32, u32>::from_op_index(flags),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    <BitField<bool, 5, 1>>::MASK_BOOL | <BitField<bool, 6, 1>>::MASK_BOOL,
                ),
            ),
        )
        .base;
        // Load global receiver if sloppy else use undefined.
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, strict_d = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new_op_index(strict_check, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<
                        V<Object>,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        List1,
                    >(
                        strict_d as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        V::<Object>::from_v::<Undefined>(undefined_node),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let context_map = Self::load_map(this, V::<Object>::from_v::<Context>(callee_context));
                    let callee_native_context =
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field::<
                            NativeContext,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            V::<Object>::from_v::<Map>(context_map),
                            &AccessBuilder::for_map_native_context(),
                        );
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<
                        V<Object>,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        List1,
                    >(
                        strict_d as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field::<
                            Object,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            V::<Object>::from_v::<NativeContext>(callee_native_context),
                            &AccessBuilder::for_context_slot_known_pointer(ContextField::GLOBAL_PROXY_INDEX as usize),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_object_v_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >(strict_d as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)
    }

    #[inline]
    pub unsafe fn load_context_from_js_function(this: *mut Self, js_function: V<JSFunction>) -> V<Context> {
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field::<
            Context,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::<Object>::from_v::<JSFunction>(js_function),
            &AccessBuilder::for_js_function_context(),
        )
    }

    #[inline]
    pub unsafe fn build_suspend(
        this: *mut Self,
        value: V<Object>,
        import_data: V<Object>,
        suspender: V<Object>,
        old_sp: *mut V<Word64>,
        old_limit: V<Word64>,
    ) -> V<Object> {
        // If value is a promise, suspend to the js-to-wasm prompt, and resume later
        // with the promise's resolved value.
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this, value));
        rt::object!(ScopedVar<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp_var = ScopedVar::<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_const_or_v::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, usize, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1>(this, ConstOrV::<Word64, usize>::from_v(*old_sp)));
        let native_context = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            import_data.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmImportData, native_context) as i32,
        );
        let promise_ctor =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<FixedArray>::from_op_index(native_context),
                ContextField::PROMISE_FUNCTION_INDEX as i32,
            )
            .base;
        let promise_resolve = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::get_builtin_pointer_target::<List1>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, builtin::PromiseResolve);
        let resolve_call_desc = get_builtin_call_descriptor(
            builtin::PromiseResolve,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 16>, resolve_args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::of(&[promise_ctor, value.base, native_context]), rt::zeroed!(allocator<OpIndex>)));
        let promise = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
            AnyOrNone,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::<CallTarget>::from_op_index(promise_resolve),
            OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
            vector_of::<SmallVector<OpIndex, 16>, OpIndex>(resolve_args).to_op_index_vector(),
            resolve_call_desc,
            OpEffects::new().can_call_anything(),
        )
        .base;
        let on_fulfilled =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                suspender.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmSuspenderObject, resume) as i32,
            ));
        let on_rejected =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                suspender.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmSuspenderObject, reject) as i32,
            ));
        let promise_then = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::get_builtin_pointer_target::<List1>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, builtin::PerformPromiseThen);
        let then_call_desc = get_builtin_call_descriptor(
            builtin::PerformPromiseThen,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let isolate = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::IsolateAddress,
            ),
        );
        let promise_hook_flags =
            V::<Word32>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                isolate.base,
                LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                MemoryRepresentation::uint32(),
                Isolate::promise_hook_flags_offset(),
            ));
        // LINT.IfChange(PromiseHookFlags)
        let hook_mask =
            <BitField<bool, 1, 1>>::MASK_BOOL | <BitField<bool, 2, 1>>::MASK_BOOL | <BitField<bool, 3, 1>>::MASK_BOOL;
        // LINT.ThenChange(../../codegen/code-stub-assembler.cc:PromiseHookFlags)
        let needs_hook = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(promise_hook_flags),
            ConstOrV::<Word32, u32>::new(hook_mask),
        );
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, var_throwaway = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this, V::<Object>::from_v::<Undefined>(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::undefined_constant(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(needs_hook, BranchHint::False), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1>(var_throwaway as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmSuspended, initializer_list::of(&[promise, suspender.base]), V::<Context>::from_op_index(native_context), CanThrow::new(true))));
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::of(&[promise, on_fulfilled.base, on_rejected.base, Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_op_index::<List1>(var_throwaway as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>), native_context]), rt::zeroed!(allocator<OpIndex>)));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
            AnyOrNone,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::<CallTarget>::from_op_index(promise_then),
            OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
            vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
            then_call_desc,
            OpEffects::new().can_call_anything(),
        );
        let suspend = Self::get_target_for_builtin_call(this, builtin::WasmSuspend).base;
        let suspend_call_descriptor = get_builtin_call_descriptor(
            builtin::WasmSuspend,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, *old_sp, old_limit);
        let resolved = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<Object>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::<CallTarget>::from_op_index(suspend),
            initializer_list::of(&[suspender.base]),
            suspend_call_descriptor,
            OpEffects::new().can_call_anything(),
        );
        Var::<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<
            ConstOrV<Word64, usize>,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            List1,
        >(
            old_sp_var as *mut Var<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ConstOrV::<Word64, usize>::from_v(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::build_switch_to_the_central_stack::<
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                old_limit,
            )),
        );
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<
            V<Object>,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            List1,
        >(result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, resolved);
        *old_sp =
            Var::<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_word64_v::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(old_sp_var as *const Var<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>);
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_object_v_2::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >(result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)
    }

    #[inline]
    pub unsafe fn build_multi_return_fixed_array_from_iterable(
        this: *mut Self,
        iterable: OpIndex,
        context: V<Context>,
    ) -> V<FixedArray> {
        let length = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::smi_constant(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            Smi::from_intptr(Signature::<CanonicalValueType>::return_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            ) as isize),
        );
        V::from_op_index(Self::call_builtin_assembler(
            this,
            builtin::IterableToFixedArrayForWasm,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            iterable,
            length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn safe_store(
        this: *mut Self,
        offset: i32,
        type_: CanonicalValueType,
        base: OpIndex,
        mut value: OpIndex,
    ) {
        let alignment: i32 = rt::rem(offset, type_.base.value_kind_full_size());
        let mut rep = MemoryRepresentation::from_machine_representation(type_.base.machine_representation());
        if rep.is_compressible_tagged() {
            // We are storing tagged value to off-heap location, so we need to store
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::uint_ptr();
            value =
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::bitcast_tagged_to_word_ptr::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<Object>::from_op_index(value),
                )
                .base;
        }
        let store_kind: LoadOpKind = if alignment == 0 || SupportedOperations::is_unaligned_store_supported(rep) {
            LoadOpKind::raw_aligned()
        } else {
            LoadOpKind::raw_unaligned()
        };
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            base,
            value,
            store_kind,
            rep,
            WriteBarrierKind::NoWriteBarrier,
            offset,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn build_load_call_target_from_exported_function_data(
        this: *mut Self,
        function_data: V<WasmFunctionData>,
    ) -> V<Word64> {
        // TODO(sroettger): this code should do a signature check, but it's only
        // used for CAPI.
        let internal = V::<WasmInternalFunction>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_protected_pointer_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmFunctionData>(function_data),
                LoadOpKind::tagged_base().immutable(),
                offset_of!(WasmFunctionData, protected_internal) as i32,
            ),
        );
        let code_pointer =
            V::<Word32>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                internal.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::uint32(),
                offset_of!(WasmInternalFunction, call_target) as i32,
            ));
        let entry_size_log2: usize = 4;
        V::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_optional_op_index_u8::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ExternalReference::wasm_code_pointer_table(),
                ),
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::change_uint32_to_uint_ptr(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        code_pointer,
                    )
                    .base,
                ),
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uint_ptr(),
                0,
                entry_size_log2 as u8,
            ),
        )
    }

    #[inline]
    pub unsafe fn safe_load(this: *mut Self, base: OpIndex, offset: i32, type_: CanonicalValueType) -> OpIndex {
        let alignment: i32 = rt::rem(offset, type_.base.value_kind_full_size());
        let mut rep = MemoryRepresentation::from_machine_representation(type_.base.machine_representation());
        if rep.is_compressible_tagged() {
            // We are loading tagged value from off-heap location, so we need to load
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::uint_ptr();
        }
        let load_kind: LoadOpKind = if alignment == 0 || SupportedOperations::is_unaligned_load_supported(rep) {
            LoadOpKind::raw_aligned()
        } else {
            LoadOpKind::raw_unaligned()
        };
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            base,
            load_kind,
            rep,
            offset,
        )
    }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn abort_if_not(this: *mut Self, condition: V<Word32>, abort_reason: AbortReason) {
        if !FlagValues::DEBUG_CODE.to_bool() {
            return;
        }
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(condition, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let message_id =
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::number_constant_f64::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            abort_reason as i32 as f64,
                        );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        FunctionId::Abort,
                        initializer_list::of(&[message_id.base]),
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::no_context_constant(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                        ),
                        CanThrow::new(true),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Overload for the inlined JS-to-Wasm wrapper.
    /// Returns the result of the Wasm function converted to a JS value.
    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: ConstVector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            check_ge_4!(
                arguments.size(),
                wasm_param_count.wrapping_add(param_offset),
                c"arguments.size() >= wasm_param_count + param_offset"
            );
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) =
                    *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), Linkage::JS_CALL_CLOSURE_PARAM_INDEX, RegisterRepresentation::tagged(), std::ptr::null::<i8>()));
            js_context = V::<Context>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)), RegisterRepresentation::tagged(), std::ptr::null::<i8>()));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), i + param_offset, RegisterRepresentation::tagged(), std::ptr::null::<i8>());
            }
        }
        if !is_js_compatible_signature((*this).sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )));
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js {
            let sfi = Self::load_shared_function_info::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(this, V::<Object>::from_v::<JSFunction>(js_closure));
            let function_data = V::<WasmFunctionData>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                    (),
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<HeapObject>::from_v::<SharedFunctionInfo>(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ),
            );
            internal = OptionalV::<WasmInternalFunction>::from_v(V::<WasmInternalFunction>::cast::<Object>(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_protected_pointer_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<Object>::from_v::<WasmFunctionData>(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = Self::from_js::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
                SelectLoweringReducerGraphEmitter,
            >(
                this,
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 16>>::index_mut(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::get_param(
                    (*this).sig as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::from_op_index(OpIndex::invalid());
            }
            *<SmallVector<OpIndex, 16>>::index_mut(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let pair { first: target, second: implicit_arg } = if (*this).is_inlining_into_js {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg_direct_handle::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, DirectHandle::<WasmInternalFunction>::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, internal.value())
            };
            *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig,
                target,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v::<Object>(Self::convert_wasm_results_to_js::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            SelectLoweringReducerGraphEmitter,
        >(this, vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns), js_context))
    }

    /// Overload for the "regular" non-inlined compiled JS-to-Wasm wrapper.
    pub unsafe fn build_js_to_wasm_wrapper(this: *mut Self) {
        let result = Self::build_js_to_wasm_wrapper_with_inlined_internal_function(
            this,
            Handle::<WasmInternalFunction>::new(),
            V::<Context>::from_op_index(OpIndex::invalid()),
            ConstVector::<OpIndex>::new(),
            OptionalV::<LazyFrameState>::new(),
            LazyDeoptOnThrow::new(false),
            OptionalV::<EagerFrameState>::from_index_op_index(OpIndex::invalid()),
        );
        if result.base.valid() {
            // Invalid signature.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                result.base,
            );
        }
    }

    pub unsafe fn build_wasm_to_js_wrapper(
        this: *mut Self,
        kind: ImportCallKind,
        expected_arity: i32,
        suspend: Suspend,
    ) {
        // Wasm-to-JS wrappers need to be isolate-independent (as of now).
        let wasm_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let ref_ =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            );
        for i in 0..wasm_count {
            let rep =
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    Signature::<CanonicalValueType>::get_param(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    )
                    .base,
                );
            *<SmallVector<OpIndex, 16>>::index_mut(wasm_params, i as usize) = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 1 + i, rep, std::ptr::null::<i8>());
        }
        let native_context =
            V::<Context>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ref_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmImportData, native_context) as i32,
            ));
        if matches!(kind, ImportCallKind::RuntimeTypeError) {
            // =======================================================================
            // === Runtime type_error =================================================
            // =======================================================================
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).base.zone,
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                native_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )));
            return;
        }
        let pair { first: mut old_sp, second: old_limit } = WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::build_switch_to_the_central_stack_if_needed::<
            List1,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        );
        let mut suspender = OpIndex::invalid();
        if matches!(suspend, Suspend::Suspend) {
            {
                suspender = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        IsolateFieldId::ActiveSuspender,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                );
            }
            if V8_FLAGS.stress_wasm_stack_switching.to_bool() {
                let for_stress_testing =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::<MaybeObject>::from_v::<Object>(
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<
                                Object,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                )),
                                V::<Object>::from_op_index(suspender),
                                offset_of!(WasmSuspenderObject, resume) as i32,
                            ),
                        ),
                        V::<MaybeObject>::from_v::<Undefined>(
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
                                Undefined,
                                { RootIndex::UndefinedValue as u16 },
                            >(rt::base_after::<AssemblerData, _, _>(
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ),
                            )),
                        ),
                    );
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(for_stress_testing, BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, CanThrow::new(true));
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                                (),
                                (),
                                (),
                            >(rt::base_after::<AssemblerData, _, _>(
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ),
                            ));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            // If {old_sp} is null, it must be that we were on the central stack
            // before entering the wasm-to-js wrapper, which means that there are JS
            // frames in the current suspender. JS frames cannot be suspended, so
            // trap.
            let active_stack_has_js_frames = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0)), ConstOrV::<Word64, usize>::from_v(old_sp)).base;
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new_op_index(active_stack_has_js_frames, BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ),
                            ),
                            FunctionId::ThrowWasmJSPISuspendError,
                            initializer_list::<OpIndex>::new(),
                            native_context,
                            CanThrow::new(true),
                        );
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            (),
                            (),
                            (),
                        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )));
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            if V8_FLAGS.wasm_wasmfx.to_bool() {
                // Also check that potential inactive WasmFX stacks don't contain host
                // frames.
                let isolate = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    IsolateFieldId::IsolateAddress,
                );
                let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                {
                    let mut t_2 = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                    FixedSizeSignature0::<MachineType>::returns(&raw mut t_2, MachineType::Int32());
                    FixedSizeSignature::<MachineType, 1, 0, 1>::params(
                        &raw mut sig,
                        &raw mut t_2,
                        MachineType::Pointer(),
                    );
                }
                let has_js_frames = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_c_initializer_list::<List1>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, &raw mut sig as *const MachineSignature, ExternalReference::wasm_suspender_has_js_frames(), initializer_list::of(&[isolate]));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new_op_index(has_js_frames, BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, CanThrow::new(true));
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                                (),
                                (),
                                (),
                            >(rt::base_after::<AssemblerData, _, _>(
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ),
                            ));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
        }
        let pushed_count = expected_arity.max(wasm_count);
        // Check that the central stack has enough space for the outgoing parameters
        // when they exceed the deoptimization stack limit slack (otherwise the JS
        // callee's entry stack check is sufficient).
        if pushed_count.wrapping_add(1) as isize * SYSTEM_POINTER_SIZE as isize
            > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as isize
        {
            let stack_limit = V::<Word64>::from_op_index(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        IsolateFieldId::RealJsLimit,
                    ),
                    LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                    MemoryRepresentation::uint_ptr(),
                    0,
                ),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_pointer_greater_than_2::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), stack_limit, StackCheckKind::Wasm), BranchHint::True), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ),
                            ),
                            FunctionId::ThrowStackOverflow,
                            initializer_list::<OpIndex>::new(),
                            native_context,
                            CanThrow::new(true),
                        );
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            (),
                            (),
                            (),
                        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )));
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        let undefined_node = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
            Undefined,
            { RootIndex::UndefinedValue as u16 },
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
        // 5 extra arguments: receiver, new target, arg count, dispatch handle and
        // context.
        let has_dispatch_handle: bool = if matches!(kind, ImportCallKind::UseCallBuiltin) { false } else { true };
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(pushed_count.wrapping_add(4).wrapping_add(if has_dispatch_handle { 1 } else { 0 }) as usize, rt::zeroed!(allocator<OpIndex>)));
        let _cmp = cmp_lt_impl_lhs_u16(<SmallVector<OpIndex, 16>>::size(args), u16::MAX);
        rt::check!(
            _cmp,
            v8_fatal,
            c"args.size() < std::numeric_limits< decltype(compiler::turboshaft::Operation::input_count)>::max()"
        );
        // Position of the first wasm argument in the JS arguments.
        let mut pos: i32 = if matches!(kind, ImportCallKind::UseCallBuiltin) { 3 } else { 1 };
        {
            rt::temp!(t_2, SmallVector<OpIndex, 16>);
            pos = Self::add_argument_nodes(
                this,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                pos,
                {
                    <SmallVector<OpIndex, 16>>::construct_copy::<{ INLINE_SIZE_16 }>(t_2.p(), wasm_params);
                    t_2.live()
                },
                (*this).sig,
                native_context,
            );
        }
        for _ in wasm_count..expected_arity {
            *<SmallVector<OpIndex, 16>>::index_mut(args, pos as usize) = undefined_node.base;
            pos = pos.wrapping_add(1);
        }
        let callable_node = V::<JSFunction>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ref_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmImportData, callable) as i32,
            ),
        );
        let mut call: OpIndex = match kind {
            ImportCallKind::JSFunction => {
                let call_descriptor = Linkage::get_js_call_descriptor_u16(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    false,
                    pushed_count.wrapping_add(1),
                    js_parameter_count(expected_arity) as u16,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                let callee_context = Self::load_context_from_js_function(this, callable_node);
                // Determine receiver at runtime.
                *<SmallVector<OpIndex, 16>>::index_mut(args, 0) =
                    Self::build_receiver_node(this, callable_node, callee_context, undefined_node).base;
                *<SmallVector<OpIndex, 16>>::index_mut(args, pos as usize) = undefined_node.base;
                pos = pos.wrapping_add(1); // new target
                *<SmallVector<OpIndex, 16>>::index_mut(args, pos as usize) =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        js_parameter_count(wasm_count),
                    )
                    .base;
                pos = pos.wrapping_add(1); // argument count
                *<SmallVector<OpIndex, 16>>::index_mut(args, pos as usize) =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        *JSDispatchHandle::value(PLACEHOLDER_DISPATCH_HANDLE_STATIC.p()),
                    )
                    .base;
                pos = pos.wrapping_add(1);
                *<SmallVector<OpIndex, 16>>::index_mut(args, pos as usize) = callee_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<CallTarget>::from_v::<JSFunction>(callable_node),
                    OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                    vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                )
                .base
            }
            ImportCallKind::UseCallBuiltin => {
                let target = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::get_builtin_pointer_target::<List1>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, builtin::Call_ReceiverIsAny);
                *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = callable_node.base;
                *<SmallVector<OpIndex, 16>>::index_mut(args, 1) =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        js_parameter_count(wasm_count),
                    )
                    .base;
                *<SmallVector<OpIndex, 16>>::index_mut(args, 2) = undefined_node.base;
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    &CallTrampolineDescriptor::new().base.base,
                    wasm_count.wrapping_add(1),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallBuiltinPointer,
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                // The native_context is sufficient here, because all kind of callables
                // which depend on the context provide their own context. The context
                // here is only needed if the target is a constructor to throw a
                // type_error, if the target is a native function, or if the target is a
                // callable JSObject, which can only be constructed by the runtime.
                *<SmallVector<OpIndex, 16>>::index_mut(args, pos as usize) = native_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<CallTarget>::from_op_index(target),
                    OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                    vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                )
                .base
            }
            _ => unimplemented!(),
        };
        if matches!(suspend, Suspend::Suspend) {
            call = Self::build_suspend(
                this,
                V::<Object>::from_op_index(call),
                V::<Object>::from_op_index(ref_),
                V::<Object>::from_op_index(suspender),
                &raw mut old_sp,
                old_limit,
            )
            .base;
        }
        // Convert the return value(s) back.
        let mut val = OpIndex::new();
        rt::object!(SmallVector<OpIndex, 8>, wasm_values = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            val = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
            )
            .base;
        } else if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            == 1
        {
            let from_js_val = Self::from_js::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
                SelectLoweringReducerGraphEmitter,
            >(
                this,
                V::<Object>::from_op_index(call),
                native_context,
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                OptionalV::<EagerFrameState>::new(),
            );
            if !from_js_val.has_value() {
                return;
            }
            val = from_js_val.value();
        } else {
            let fixed_array = Self::build_multi_return_fixed_array_from_iterable(this, call, native_context);
            <SmallVector<OpIndex, 8>>::resize_2(
                wasm_values,
                Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>),
            );
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            {
                let from_js_val = Self::from_js::<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    SelectLoweringReducerGraphEmitter,
                >(
                    this,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_fixed_array_element(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        fixed_array,
                        i as i32,
                    ),
                    native_context,
                    Signature::<CanonicalValueType>::get_return(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    OptionalV::<EagerFrameState>::new(),
                );
                if !from_js_val.has_value() {
                    return;
                }
                *<SmallVector<OpIndex, 8>>::index_mut(wasm_values, i as usize) = from_js_val.value();
                i = i.wrapping_add(1);
            }
        }
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp, old_limit);
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) <= 1 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                val,
            );
        } else {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return_word32_2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                ),
                vector_of::<SmallVector<OpIndex, 8>, OpIndex>(wasm_values).to_op_index_vector(),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn build_wasm_stack_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let stack_metadata = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let mut arg_buffer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                1,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let func_ref = V::<WasmFuncRef>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                stack_metadata.base,
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uncompressed_tagged_pointer(),
                StackMemory::func_ref_offset(),
            ),
        );
        // A a shared wasm object could flow here, but we don't need to mark it as
        // shared for TSAN purposes, because we already did so when it flowed into JS.
        Self::abort_if_not(
            this,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::has_instance_type(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmFuncRef>(func_ref),
                instance_types::WASM_FUNC_REF_TYPE,
                SharedFlag::new(false),
            ),
            AbortReason::UnexpectedInstanceType,
        );
        let pair { first: target, second: instance } = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::load_internal_function_from_func_ref::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), (), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, func_ref, LoadOpKind::tagged_base().immutable()));
        let mut args = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            1usize.wrapping_add(Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            )),
        );
        *args.index(0) = instance.base;
        // Unpack continuation params.
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef::<unsafe fn(usize, usize, i32)>::new::<
                WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
            >(&WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
                this_: this,
                args: &raw mut args,
                arg_buffer: &raw mut arg_buffer,
            }),
        );
        let mut returns = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>),
        );
        Self::build_call_wasm_from_wrapper(
            this,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            (*this).sig,
            target,
            args,
            returns,
            OptionalV::<LazyFrameState>::new(),
            LazyDeoptOnThrow::new(false),
        );
        let pair { first: size, second: alignment } = get_buffer_size_and_alignment_for::<CanonicalValueType>(
            Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>),
        );
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            size,
            (2 * SYSTEM_POINTER_SIZE).max(alignment),
            false,
        )
        .base;
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef::<unsafe fn(usize, usize, i32)>::new::<
                WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
            >(&WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
                this_: this,
                result_buffer: &raw mut result_buffer,
                returns: &raw mut returns,
            }),
        );
        Self::call_builtin_op_index::<WasmFXReturnDescriptor>(
            this,
            builtin::WasmFXReturn,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            result_buffer,
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn build_capi_call_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 8>, incoming_params = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        // Instance.
        <SmallVector<OpIndex, 8>>::push_back(
            incoming_params,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ),
        );
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
            as i32
        {
            <SmallVector<OpIndex, 8>>::push_back(incoming_params, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), i + 1, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize).base), std::ptr::null::<i8>()));
            i += 1;
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range = Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            param_bytes = param_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let stack_slot_bytes = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 { AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0) } else { AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), stack_slot_bytes, DOUBLE_ALIGNMENT as i32, false) }).base;
        let mut offset: i32 = 0;
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            ) {
                let type_ =
                    Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i);
                // Start from the parameter with index 1 to drop the instance_node.
                Self::safe_store(
                    this,
                    offset,
                    type_,
                    values,
                    *<SmallVector<OpIndex, 8>>::index_mut(incoming_params, i + 1),
                );
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
                i += 1;
            }
        }
        let function_node =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 8>>::index_mut(incoming_params, 0)),
                offset_of!(WasmImportData, callable) as i32,
            );
        let shared = V::<HeapObject>::from_v::<SharedFunctionInfo>(Self::load_shared_function_info::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(this, function_node));
        let function_data = V::<WasmFunctionData>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                shared,
                LoadOpKind::tagged_base(),
                CppHeapPointerTagRange::new(WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            ),
        );
        let host_data_foreign =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmFunctionData>(function_data),
                offset_of!(WasmCapiFunctionData, embedder_data) as i32,
            );
        let c_entry_fp = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::CEntryFP,
            ),
        );
        let fp_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::frame_pointer::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )))
        .base;
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            c_entry_fp.base,
            fp_value,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let call_target = Self::build_load_call_target_from_exported_function_data(this, function_data);
        // Parameters: Address host_data_foreign, Address arguments.
        let mut host_sig = rt::room!(FixedSizeSignature<MachineType, 1, 2, 3>);
        {
            let mut t = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
            FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Pointer());
            FixedSizeSignature::<MachineType, 1, 0, 1>::params_4(
                &raw mut host_sig,
                &raw mut t,
                MachineType::AnyTagged(),
                MachineType::Pointer(),
            );
        }
        let return_value =
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_c_op_index::<List1>(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                &raw mut host_sig as *const MachineSignature,
                call_target.base,
                initializer_list::of(&[host_data_foreign.base, values]),
            );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word64, usize>::from_op_index(return_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0))), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                    let call_descriptor = Linkage::get_stub_call_descriptor(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw const interface_descriptor.base.base, StaticCallInterfaceDescriptor::<WasmRethrowExplicitContextDescriptor>::get_stack_parameter_count::<5, FirstInvalidRegisterHelper<5, 1>, FirstInvalidRegisterHelper<5, 2>, 2, FirstInvalidRegisterHelper<5, 3>, 3, FirstInvalidRegisterHelper<5, 4>, 4, FirstInvalidRegisterHelper_2<5>, 5, (), 0, StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>, { WasmRethrowExplicitContextDescriptor::MAX_REGISTER_PARAMS }>(), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), StubCallMode::CallBuiltinPointer);
                    let ts_call_descriptor = TSCallDescriptor::create(
                        call_descriptor,
                        CanThrow::new(true),
                        LazyDeoptOnThrow::new(false),
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let rethrow_call_target =
                        Self::get_target_for_builtin_call(this, builtin::WasmRethrowExplicitContext).base;
                    let context = V::<Context>::from_op_index(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            *<SmallVector<OpIndex, 8>>::index_mut(incoming_params, 0),
                            LoadOpKind::tagged_base(),
                            MemoryRepresentation::tagged_pointer(),
                            offset_of!(WasmImportData, native_context) as i32,
                        ),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<AnyOrNone>(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::<CallTarget>::from_op_index(rethrow_call_target),
                        initializer_list::of(&[return_value, context.base]),
                        ts_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )));
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 0 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                )
                .base,
            );
        } else {
            rt::object!(SmallVector<OpIndex, 8>, returns = <SmallVector<OpIndex, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(return_count, rt::zeroed!(allocator<OpIndex>)));
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = Self::safe_load(this, values, offset, type_);
                *<SmallVector<OpIndex, 8>>::index_mut(returns, i) = val;
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return_word32_2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                ),
                vector_of::<SmallVector<OpIndex, 8>, OpIndex>(returns).to_op_index_vector(),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn build_c_wasm_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let code_entry = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::CodeEntry as i32,
                RegisterRepresentation::word32(),
                std::ptr::null::<i8>(),
            ),
        );
        let object_ref = V::<Object>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::ObjectRef as i32,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ),
        );
        let arg_buffer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::ArgumentsBuffer as i32,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let c_entry_fp = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::CEntryFp as i32,
                RegisterRepresentation::word_ptr(),
                std::ptr::null::<i8>(),
            ),
        );
        let fp_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::frame_pointer::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            fp_value.base,
            c_entry_fp.base,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_arg_count.wrapping_add(1), rt::zeroed!(allocator<OpIndex>))); // +1 for instance.
        let mut pos: usize = 0;
        let instance_data = V::<WasmTrustedInstanceData>::cast::<Object>(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<HeapObject>::cast::<Object>(object_ref),
                LoadOpKind::tagged_base().immutable(),
                CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
                offset_of!(WasmInstanceObject, trusted_data) as i32,
            ),
        );
        *<SmallVector<OpIndex, 16>>::index_mut(args, pos) = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range = Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            *<SmallVector<OpIndex, 16>>::index_mut(args, pos) = Self::safe_load(this, arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                false,
            ),
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let catch_block =
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ));
        let call: OpIndex = {
            let _scope = rt::scoped(CatchScopeImpl::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::new(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ),
                catch_block,
            ));
            let frame_state = OptionalV::<LazyFrameState>::nullopt();
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                AnyOrNone,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<CallTarget>::from_v::<Word32>(code_entry),
                frame_state,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
                descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
        };
        // Handle success: store the return value(s).
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 1 {
            Self::safe_store(
                this,
                0,
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                arg_buffer.base,
                call,
            );
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection_any(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::<Any>::from_op_index(call), i as u16, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, type_.base)).base;
                Self::safe_store(this, offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
        }
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0).base);
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            catch_block,
        );
        let exception = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::catch_block_begin_3(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            exception.base,
        );
    }

    pub unsafe fn build_js_fast_api_call_wrapper(this: *mut Self, callable: DirectHandle<JSReceiver>) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let import_data = V::<WasmImportData>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ),
        );
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            ) {
                <SmallVector<OpIndex, 16>>::push_back(wasm_params, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), (i + 1) as i32, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i).base), std::ptr::null::<i8>()));
                i += 1;
            }
        }
        let native_context =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<NativeContext>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmImportData>(import_data),
                offset_of!(WasmImportData, native_context) as i32,
            );
        let context_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::Context,
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            context_address.base,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::bitcast_heap_object_to_word_ptr_2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<HeapObject>::from_v::<NativeContext>(native_context),
            )
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        let callable_node =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<JSReceiver>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<WasmImportData>(import_data),
                offset_of!(WasmImportData, callable) as i32,
            );
        let target: Tagged<JSFunction>;
        let target_node: V<JSFunction>;
        let receiver_node: V<Object>;
        if is_js_bound_function_heap_object(callable.deref().base) {
            {
                target = cast::<TaggedUnion<JSCallable>, Tagged<JSFunction>, JSFunction, JSCallable>(
                    JSBoundFunction::bound_target_function(
                        cast::<DirectHandle<JSReceiver>, DirectHandle<JSBoundFunction>, JSBoundFunction, JSReceiver>(
                            callable,
                        )
                        .arrow()
                        .arrow()
                        .arrow(),
                    ),
                );
            }
            {
                target_node = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<
                    JSFunction,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<Object>::from_v::<JSReceiver>(callable_node),
                    offset_of!(JSBoundFunction, bound_target_function) as i32,
                );
            }
            receiver_node =
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::<Object>::from_v::<JSReceiver>(callable_node),
                    offset_of!(JSBoundFunction, bound_this) as i32,
                );
        } else {
            target = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(callable.deref());
            target_node = V::<JSFunction>::cast::<JSReceiver>(callable_node);
            receiver_node = V::<Object>::from_v::<Undefined>(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
                    Undefined,
                    { RootIndex::UndefinedValue as u16 },
                >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))),
            );
        }
        let shared = JSFunction::shared(target.arrow());
        let api_func_data = SharedFunctionInfo::api_func_data(shared.arrow());
        // !!! Warning !!! This relies on the preceding logic to validate that this
        // overload matches the expected signature, which is generally unsafe in the
        // sandbox attacker model.
        {
            rt::check!(
                V8_FLAGS.wasm_unsafe_fast_api_wrapper.to_bool(),
                v8_fatal,
                c"v8_flags.wasm_unsafe_fast_api_wrapper"
            );
        }
        let c_function = FunctionTemplateInfo::get_c_function(api_func_data.arrow(), 0);
        let shared_function_info = Self::load_shared_function_info::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(this, V::<Object>::from_v::<JSFunction>(target_node));
        let function_template_info =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<
                FunctionTemplateInfo,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<SharedFunctionInfo>(shared_function_info),
                offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
            );
        let api_data_argument =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<Object>::from_v::<FunctionTemplateInfo>(function_template_info),
                offset_of!(FunctionTemplateInfo, callback_data) as i32,
            );
        let call_function = FastApiCallFunction { address: c_function.address, signature: c_function.signature };
        let pair { first: old_sp, second: old_limit } = WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::build_switch_to_the_central_stack_if_needed::<
            List1,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        );
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        let mut i: u32 = 0;
        while i < (*c_function.signature).argument_count() {
            if i == 0 {
                <SmallVector<OpIndex, 16>>::push_back(args, receiver_node.base);
            } else {
                <SmallVector<OpIndex, 16>>::push_back(
                    args,
                    *<SmallVector<OpIndex, 16>>::index_mut(wasm_params, (i - 1) as usize),
                );
            }
            i += 1;
        }
        let params = FastApiCallParameters::create(
            call_function,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        // It doesn't really matter what we put into {out_reps}, because we have the
        // FastApiCallLoweringReducer in the assembler stack, and it lowers the node
        // on the fly while ignoring the {out_reps} parameter.
        rt::object!(SmallVector<RegisterRepresentation, 2>, out_reps = <SmallVector<RegisterRepresentation, 2>>::construct::<{ INLINE_SIZE_2 }>());
        <SmallVector<RegisterRepresentation, 2>>::push_back_2(out_reps, RegisterRepresentation::word32());
        let return_type = *CFunctionInfo::return_info(c_function.signature);
        <SmallVector<RegisterRepresentation, 2>>::push_back_2(
            out_reps,
            RegisterRepresentation::from_c_type_info(
                return_type,
                (*(*params).c_signature()).get_int64_representation(),
            ),
        );
        let fast_call_result = V::<Tuple<Word32, Any>>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::fast_api_call(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::<LazyFrameState>::from_op_index(OpIndex::invalid()),
                api_data_argument,
                V::<Context>::from_v::<NativeContext>(native_context),
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
                params,
                vector_of::<SmallVector<RegisterRepresentation, 2>, RegisterRepresentation>(out_reps)
                    .to_register_representation_vector(),
            ),
        );
        // Projection<0> indicates parameter conversion errors. For Wasm, we only
        // choose to use Fast API Calls when parameter conversion cannot fail, so
        // we don't need to check for that here.
        if FlagValues::DEBUG_CODE.to_bool() {
            let success = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection::<
                Tuple<Word32, Any>,
                0,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                fast_call_result,
            );
            let failure = FastApiCallOp::FAILURE_VALUE;
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(success), ConstOrV::<Word32, u32>::new(failure)), BranchHint::False), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            (),
                            (),
                            (),
                        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )));
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        let value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection_tuple::<
            Word32,
            Any,
            Any,
            1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            fast_call_result,
            *<SmallVector<RegisterRepresentation, 2>>::back_mut(out_reps),
        )
        .base;
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp, old_limit);
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            value,
        );
    }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait LoadHeapNumberValue: Sized {
    unsafe fn load_heap_number_value(this: *mut Self, heap_number: V<HeapNumber>) -> V<Float64>;
}

pub trait TruncateJsPrimitiveToWord32OrDeopt: Sized {
    unsafe fn truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        object: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: FeedbackSource,
    ) -> V<Word32>;
}

#[cfg(not(feature = "libv8.so"))]
impl WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> {
    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: ConstVector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerWasmInJSInliningReducer::bind(
            WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ),
            AssemblerWasmInJSInliningReducer::new_block(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
        );
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            check_ge_4!(
                arguments.size(),
                wasm_param_count.wrapping_add(param_offset),
                c"arguments.size() >= wasm_param_count + param_offset"
            );
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) =
                    *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(
                AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                ),
            );
            js_context = V::<Context>::from_op_index(
                AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                ),
            );
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index_mut(params, i as usize) =
                    AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(
                            WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ),
                        ),
                        i + param_offset,
                        RegisterRepresentation::tagged(),
                        std::ptr::null::<i8>(),
                    );
            }
        }
        if !is_js_compatible_signature((*this).sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterfaceWasmInJSInliningReducer::wasm_call_runtime::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerWasmInJSInliningReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )));
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js {
            let sfi = Self::load_shared_function_info::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(this, V::<Object>::from_v::<JSFunction>(js_closure));
            let function_data = V::<WasmFunctionData>::cast::<Object>(
                AssemblerOpInterfaceWasmInJSInliningReducer::load_trusted_pointer::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    V::<HeapObject>::from_v::<SharedFunctionInfo>(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ),
            );
            internal = OptionalV::<WasmInternalFunction>::from_v(V::<WasmInternalFunction>::cast::<Object>(
                AssemblerOpInterfaceWasmInJSInliningReducer::load_protected_pointer_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ),
                    ),
                    V::<Object>::from_v::<WasmFunctionData>(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = Self::from_js::<
                WasmInJSInliningReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                this,
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 16>>::index_mut(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::get_param(
                    (*this).sig as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::from_op_index(OpIndex::invalid());
            }
            *<SmallVector<OpIndex, 16>>::index_mut(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let mut inlining_result = WasmBodyInliningResult::new();
        if __optional_storage_base::<WasmInlinedFunctionData, OptionalDestructBaseTrue<WasmInlinedFunctionData>>::has_value_2(&raw const (*this).inlined_function_data.base.base.base.base.base) {
            check_3!(V8_FLAGS.wasm_in_js_inlining_body, c"v8_flags.wasm_in_js_inlining_body");
            *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = AssemblerOpInterfaceWasmInJSInliningReducer::wasm_instance_data::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>))).base;
            inlining_result = WasmInJSInliningReducer::try_inline_wasm_body(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)), optional::<WasmInlinedFunctionData>::value_mut_2(&raw mut (*this).inlined_function_data), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(), lazy_deopt_on_throw);
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if AssemblerWasmInJSInliningReducer::generating_unreachable_operations(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)) {
                return V::from_op_index(OpIndex::invalid());
            } else if inlining_result.result.base.base.valid() {
                *<SmallVector<OpIndex, 1>>::index_mut(returns, 0) = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let pair { first: target, second: implicit_arg } = if (*this).is_inlining_into_js {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg_direct_handle::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, WasmInJSInliningReducer, AssemblerWasmInJSInliningReducer>(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, DirectHandle::<WasmInternalFunction>::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg::<
                    List1,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, internal.value())
            };
            *<SmallVector<OpIndex, 16>>::index_mut(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                (*this).sig,
                target,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v::<Object>(Self::convert_wasm_results_to_js::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
            WasmInJSInliningReducer,
            GraphVisitor<WasmInJSInliningReducer>,
        >(this, vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns), js_context))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    pub this_: *mut WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
    pub args: *mut Vector<OpIndex>,
    pub arg_buffer: *mut V<Word64>,
}

impl WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature::<CanonicalValueType>::get_param(
            (*(*this).this_).sig as *const Signature<CanonicalValueType>,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.base.machine_type())
        };
        *(*(*this).args).index(index.wrapping_add(1)) =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    (*this).this_
                        as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*(*this).arg_buffer).base,
                offset,
                rep,
            );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    pub this_: *mut WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
    pub result_buffer: *mut OpIndex,
    pub returns: *mut Vector<OpIndex>,
}

impl WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature::<CanonicalValueType>::get_return(
            (*(*this).this_).sig as *const Signature<CanonicalValueType>,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.base.machine_type())
        };
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            *(*this).result_buffer,
            *(*(*this).returns).index(index),
            rep,
            offset,
        );
    }
}

rt::forward!(WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure as CallWithIndex<usize, i32>: call(this: *const Self, index: usize, offset: i32) = Self::call);
rt::forward!(WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 as CallWithIndex<usize, i32>: call(this: *const Self, index: usize, offset: i32) = Self::call);

pub unsafe fn get_builtin_call_descriptor(name: Builtin, zone: *mut Zone) -> *const TSCallDescriptor {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    let call_desc = Linkage::get_stub_call_descriptor(
        /* zone */ zone,
        /* descriptor */ &raw const interface_descriptor,
        /* stack parameter count */ interface_descriptor.get_stack_parameter_count(),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(/* flags */ CallDescriptorFlag::NoFlags),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
            /* properties */ OperatorProperty::NoProperties,
        ),
        StubCallMode::CallBuiltinPointer,
    ); // stub call mode
    TSCallDescriptor::create(
        call_desc,
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

pub unsafe fn build_wasm_wrapper(
    data: *mut PipelineData,
    graph: *mut Graph,
    sig: *const CanonicalSig,
    wrapper_info: WrapperCompilationInfo,
    callable: DirectHandle<JSReceiver>,
) {
    rt::object!(zone = Zone::construct(PipelineData::allocator(data), c"BuildWasmWrapper".as_ptr()));
    rt::object!(
        assembler = AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::construct(data, graph, graph, zone)
    );
    rt::local!(
        builder = WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct(
            zone,
            assembler,
            sig,
            /* is_inlining_into_js */ false,
            optional::<WasmInlinedFunctionData>::new()
        )
    );
    match wrapper_info.code_kind {
        CodeKind::JS_TO_WASM_FUNCTION => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_js_to_wasm_wrapper(builder);
        }
        CodeKind::WASM_TO_JS_FUNCTION => {
            if matches!(wrapper_info.import_kind, ImportCallKind::WasmToJSFastApi) {
                WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_js_fast_api_call_wrapper(builder, callable);
                return;
            }
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_wasm_to_js_wrapper(builder, wrapper_info.import_kind, wrapper_info.expected_arity, wrapper_info.suspend);
        }
        CodeKind::WASM_TO_CAPI_FUNCTION => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_capi_call_wrapper(builder);
        }
        CodeKind::C_WASM_ENTRY => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_c_wasm_entry_wrapper(builder);
        }
        CodeKind::WASM_STACK_ENTRY => {
            WasmWrapperTSGraphBuilder::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_wasm_stack_entry_wrapper(builder);
        }
        _ => {
            unreachable!();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/wasm_wrappers.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
