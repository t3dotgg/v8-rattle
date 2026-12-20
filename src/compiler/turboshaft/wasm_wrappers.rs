// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag, is64};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{__optional_storage_base, optional};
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
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_3, vector_of_array_ref};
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
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterfaceWasmInJSInliningReducer,
    AssemblerWasmInJSInliningReducer, Bind, Branch, BranchAndBind, Call, CatchScopeImpl, ConditionWithHint,
    ControlFlowHelperIfState, ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer,
    ControlFlowHelperIfStateWasmInJSInliningReducer, CurrentBlock, Data, EmitProjectionReducer,
    GeneratingUnreachableOperations, Goto, GraphEmitter, GraphZone, HeapConstant, Label, LabelBase,
    LabelBaseLikelyness, LabelBase_2, Load, LoadInstanceTypeField, LoadRootRegister, NewBlock, OutputGraph,
    ReduceIfReachableChange, ReduceIfReachableComparison, ReduceIfReachableShift, ReduceIfReachableWordBinop,
    ReduceProjection, ReduceWith11Args, ReduceWith2Args, ReduceWith4Args, ReduceWith5Args, ReducerBase, Resolve,
    ScopedVar, SmiConstant, StackBottom, TaggedEqual, Var, Word32Constant, Word32Equal, WrapInTupleIfNeeded,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float32, Float64, LazyFrameState, OpIndex, OptionalOpIndex,
    OptionalV, Tuple, Untagged, V, Word, Word32, Word32Pair, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, DeoptimizeIfOp, FastApiCallOp, FastApiCallParameters,
    FrameConstantOp, LoadExternalPointerOp, LoadOp, LoadOpKind, LoadTrustedPointerOp, OpEffects,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, StoreOp, SupportedOperations, TSCallDescriptor,
    TaggedBitcastOp, TaggedBitcastOpKind, TruncateJSPrimitiveToWord32OrDeoptOp, UnreachableOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducerGraphEmitter;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceConstantContinuation, ReduceConvertUntaggedToJSPrimitiveContinuation, ReduceDeoptimizeIfContinuation,
    ReduceLoadExternalPointerContinuation, ReduceOverflowCheckedBinopContinuation, ReduceStoreContinuation,
    ReduceTaggedBitcastContinuation,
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
use crate::src::objects::tagged::Tagged;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSCallable, MaybeObject, Number};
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
    pub unsafe fn new() -> Self { Self { success: false, result: OptionalV::nullopt() } }

    #[inline]
    pub unsafe fn failed() -> Self { Self { success: false, result: OptionalV::nullopt() } }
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
        *(this as *mut WasmGraphBuilderBase<Assembler>) = WasmGraphBuilderBase::new(zone, assembler);
        (*this).is_inlining_into_js = is_inlining_into_js;
        (*this).sig = sig;
        (*this).inlined_function_data = inlined_function_data;
        // DCHECK_IMPLIES(is_inlining_into_js, __ data()->isolate());
        // DCHECK_IMPLIES(inlined_function_data, __ data()->isolate());
    }

    #[inline]
    pub unsafe fn get_target_for_builtin_call<T: Copy, U: Copy>(this: *mut Self, builtin: Builtin) -> V<Word64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: SmiConstant,
        Assembler: GeneratingUnreachableOperations + OutputGraph,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, U, (), (), (), (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<ConstantOp>,
    {
        WasmGraphBuilderBase::<Assembler>::get_target_for_builtin_call::<List1, T, U>(
            this as *mut WasmGraphBuilderBase<Assembler>,
            builtin,
            StubCallMode::CallBuiltinPointer,
        )
    }

    #[inline]
    pub unsafe fn call_builtin<Descriptor: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: index::V<T>,
        args_2: index::V<U>,
    ) -> OpIndex
    where
        Assembler: GraphZone + GeneratingUnreachableOperations + OutputGraph,
        Descriptor: New,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: SmiConstant + Call<AnyOrNone>,
        ReduceConstantContinuation<V>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, W, (), (), (), (), ()>,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<ConstantOp>,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            &<Descriptor as New>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ptr::null(),
        );
        let call_target = Self::get_target_for_builtin_call::<V, W>(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::from_v(call_target),
            initializer_list::of(&[args.base, args_2.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_op_index<Descriptor: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
    ) -> OpIndex
    where
        Assembler: GraphZone + GeneratingUnreachableOperations + OutputGraph,
        Descriptor: New_2,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: SmiConstant + Call<AnyOrNone>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, U, (), (), (), (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<ConstantOp>,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            &<Descriptor as New_2>::new() as *const Descriptor as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ptr::null(),
        );
        let call_target = Self::get_target_for_builtin_call::<T, U>(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            V::from_v(call_target),
            initializer_list::of(&[args]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_word32<T: Copy, U: Copy>(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<Word32>,
    ) -> OpIndex
    where
        Assembler: GraphZone + GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: SmiConstant + Call<AnyOrNone>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, U, (), (), (), (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<ConstantOp>,
    {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            &WasmInt32ToHeapNumberDescriptor::new() as *const WasmInt32ToHeapNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ptr::null(),
        );
        let call_target = Self::get_target_for_builtin_call::<T, U>(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            V::from_v(call_target),
            initializer_list::of(&[args.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    /// Generate a call to the AllocateJSArray builtin.
    #[inline]
    pub unsafe fn build_call_allocate_js_array<T: Copy, U: Copy>(
        this: *mut Self,
        array_length: V<Number>,
        context: V<Object>,
    ) -> V<JSArray>
    where
        Assembler: GraphZone + GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: SmiConstant + Call<AnyOrNone>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, U, (), (), (), (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<ConstantOp>,
    {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V::from_op_index(Self::call_builtin::<WasmAllocateJSArrayDescriptor, Number, Object, T, U>(
            this,
            builtin::WasmAllocateJSArray,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            array_length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn heap_number_to_float64<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<HeapNumber>,
    ) -> index::V<Float64>
    where
        Assembler: GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Word32Constant + Load,
        ReduceLoadExternalPointerContinuation<T>:
            ReduceWith2Args<index::V<Word32>, ExternalPointerTag, OpIndex, U, V, W, X, (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<LoadExternalPointerOp>,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_field::<
            Float64,
            T,
            EmitProjectionReducer<T>,
            Assembler,
            LoadExternalPointerOp,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::from_v(input),
            &AccessBuilder::for_heap_number_value(),
        )
    }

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
            + Resolve<Word64, usize, (), (), (), (), ()>
            + Load
            + BranchAndBind
            + WordPtrEqual,
        Assembler: GeneratingUnreachableOperations + OutputGraph + CurrentBlock + NewBlock + Data,
        ReduceTaggedBitcastContinuation<T>: ReduceWith4Args<
                OpIndex,
                RegisterRepresentation,
                RegisterRepresentation,
                TaggedBitcastOpKind,
                OpIndex,
                U,
                V,
                W,
                (),
                X,
                0,
                (),
            >,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<TaggedBitcastOp>,
    {
        if V8_FLAGS.wasm_shared.to_value() {
            let flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_page_flags::<
                    T,
                    EmitProjectionReducer<T>,
                    Assembler,
                    TaggedBitcastOp,
                    U,
                    V,
                    W,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    input,
                );
            let page_flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(flags),
                    ConstOrV::new(MemoryChunk::IN_SHARED_HEAP.to_mask_type()),
                );
            if *SharedFlag::to_ref(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as WordPtrEqual>::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as WordPtrEqual>::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(<Assembler as Data>::data(WasmGraphBuilderBase::asm(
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
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            wrapper.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMapWrapper, wrapped) as i32,
        ));
        custom_map
    }

    /// {input} must already be non-i31.
    #[inline]
    pub unsafe fn build_check_indexed_struct_or_array<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        mut input: index::V<Object>,
        type_: CanonicalValueType,
        done: *mut Label<LabelBase<false, Object>>,
        type_error: *mut Label<LabelBase_2<false>>,
    ) where
        Assembler: GeneratingUnreachableOperations + CurrentBlock + NewBlock + Data + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: BranchAndBind
            + Word32Equal
            + LoadInstanceTypeField
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant
            + Load
            + HeapConstant<WeakFixedArray>
            + LoadRootRegister
            + Resolve<Word64, usize, (), (), (), (), ()>
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + TaggedEqual
            + Goto
            + ReduceIfReachableShift<Word32, index::V<Word32>>
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>,
        ReduceTaggedBitcastContinuation<T>: ReduceWith4Args<
                OpIndex,
                RegisterRepresentation,
                RegisterRepresentation,
                TaggedBitcastOpKind,
                OpIndex,
                U,
                V,
                W,
                (),
                X,
                0,
                (),
            >,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<TaggedBitcastOp> + WrapInTupleIfNeeded<LoadExternalPointerOp>,
        ReduceLoadExternalPointerContinuation<T>:
            ReduceWith2Args<index::V<Word32>, ExternalPointerTag, OpIndex, U, V, W, X, (), ()>,
    {
        let type_canonicalizer = get_type_canonicalizer();
        let is_descriptor = V8_FLAGS.wasm_merged_descriptors.to_value()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::has_instance_type::<T, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, SharedFlag::new(false)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
            input = index::V::<Object>::from_v(Self::unwrap_custom_map(this, input));
        }
        let object_map = Self::load_map::<T, U, V, W, X>(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<
                { RootIndex::WasmCanonicalRtts as u16 },
                WeakFixedArray,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )));
        let cached_map = index::V::<Object>::cast(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load_field::<
            Any,
            T,
            EmitProjectionReducer<T>,
            Assembler,
            LoadExternalPointerOp,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::from_v(canonical_rtts),
            &AccessBuilder::for_weak_fixed_array_slot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_word_ptr_to_tagged::<Map, T, EmitProjectionReducer<T>, Assembler, TaggedBitcastOp, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_tagged_to_word_ptr::<T, EmitProjectionReducer<T>, Assembler, TaggedBitcastOp, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), cached_map)), ConstOrV::new(!WEAK_HEAP_OBJECT_MASK))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<_, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as TaggedEqual>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v(object_map), index::V::<MaybeObject>::from_v(supertype_rtt)), BranchHint::None), done, &TupleV::from_value(input));
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
            return;
        }
        if !is_descriptor {
            let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), object_map);
            let expected_instance_type: InstanceType = match type_.base.ref_type_kind() {
                RefTypeKind::Struct => instance_types::WASM_STRUCT_TYPE,
                RefTypeKind::Array => instance_types::WASM_ARRAY_TYPE,
                RefTypeKind::Cont | RefTypeKind::Function | RefTypeKind::Other => unreachable!(),
            };
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as Word32Equal>::word32_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(expected_instance_type as u32)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
        }
        let rtt_depth = TypeCanonicalizer::get_subtyping_depth_slow(type_canonicalizer, type_.ref_index());
        let type_info =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_wasm_type_info(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                object_map,
            );
        if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
            let supertypes_length =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::untag_smi::<
                    T,
                    EmitProjectionReducer<T>,
                    Assembler,
                    TaggedBitcastOp,
                    U,
                    V,
                    W,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    index::V::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                    >::load(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<Assembler>,
                        )),
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::uint32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::new(rtt_depth as u32), ConstOrV::<Word32, u32>::from_v(supertypes_length)), BranchHint::None), type_error, rt::zeroed!(tuple_0));
        }
        let maybe_match = index::V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
        >::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            type_info.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            WasmTypeInfo::SUPERTYPES_OFFSET + TAGGED_SIZE * rtt_depth as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto_if::<_, *const TupleV<index::V<Object>>, TupleV<index::V<Object>>, TupleV<index::V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as TaggedEqual>::tagged_equal(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), index::V::<MaybeObject>::from_v(maybe_match), index::V::<MaybeObject>::from_v(supertype_rtt)), BranchHint::None), done, &TupleV::from_value(input));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_goto::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            type_error,
            rt::zeroed!(tuple_0),
        );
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
        ReduceDeoptimizeIfContinuation<T>: ReduceWith4Args<
                index::V<Word32>,
                index::V<EagerFrameState>,
                bool,
                *const DeoptimizeParameters,
                OpIndex,
                U,
                V,
                W,
                (),
                X,
                0,
                (),
            >,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<DeoptimizeIfOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ObjectIsBigint + SmiConstant + Call<AnyOrNone>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, W, (), (), (), (), ()>,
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
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::deoptimize_if_not_deoptimize_reason::<T, EmitProjectionReducer<T>, Assembler, DeoptimizeIfOp, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as ObjectIsBigint>::object_is_bigint(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), input), caller_frame_state.value(), DeoptimizeReason::NotABigInt, &FeedbackSource::new());
        }
        let target: OpIndex = if is64() {
            Self::get_target_for_builtin_call::<T, W>(this, builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            Self::get_target_for_builtin_call::<T, W>(this, builtin::BigIntToI32Pair).base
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
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ptr::null(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as Call<AnyOrNone>>::call(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            index::V::<CallTarget>::from_op_index(target),
            OptionalV::<LazyFrameState>::new(),
            vector_of_array_ref(&raw mut call_args).to_vector(),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn load_map<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        object: index::V<Object>,
    ) -> index::V<Map>
    where
        Assembler: GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Word32Constant + Load,
        ReduceLoadExternalPointerContinuation<T>:
            ReduceWith2Args<index::V<Word32>, ExternalPointerTag, OpIndex, U, V, W, X, (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<LoadExternalPointerOp>,
    {
        // TODO(thibaudm): Handle map packing.
        let map_word = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_map_field::<
            T,
            EmitProjectionReducer<T>,
            Assembler,
            LoadExternalPointerOp,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            object,
            SharedFlag::new(false),
        );
        map_word
    }

    #[inline]
    pub unsafe fn load_shared_function_info<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        js_function: index::V<Object>,
    ) -> index::V<SharedFunctionInfo>
    where
        Assembler: GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Word32Constant + Load,
        ReduceLoadExternalPointerContinuation<T>:
            ReduceWith2Args<index::V<Word32>, ExternalPointerTag, OpIndex, U, V, W, X, (), ()>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<LoadExternalPointerOp>,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_field::<
            SharedFunctionInfo,
            T,
            EmitProjectionReducer<T>,
            Assembler,
            LoadExternalPointerOp,
            U,
            V,
            W,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
        Assembler: GeneratingUnreachableOperations
            + OutputGraph
            + ReduceProjection
            + NewBlock
            + Bind
            + CurrentBlock
            + GraphZone,
        ReduceConvertUntaggedToJSPrimitiveContinuation<T>: ReduceWith5Args<
                index::V<Untagged>,
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                RegisterRepresentation,
                ConvertUntaggedToJSPrimitiveOpInputInterpretation,
                CheckForMinusZeroMode,
                OpIndex,
                W,
                X,
                U,
                Y,
                (),
                (),
            >,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>
            + WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<TaggedBitcastOp>
            + WrapInTupleIfNeeded<ConstantOp>,
        ReduceOverflowCheckedBinopContinuation<T>: ReduceWith4Args<
                index::V<Word32>,
                index::V<Word32>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
                OpIndex,
                U,
                (),
                (),
                (),
                (),
                0,
                (),
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>: Word32Constant
            + Branch
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + Goto
            + SmiConstant
            + Call<AnyOrNone>,
        ReduceTaggedBitcastContinuation<T>: ReduceWith4Args<
                OpIndex,
                RegisterRepresentation,
                RegisterRepresentation,
                TaggedBitcastOpKind,
                OpIndex,
                W,
                X,
                U,
                (),
                Y,
                0,
                (),
            >,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, U, (), (), (), (), ()>,
    {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::convert_int32_to_number::<T, EmitProjectionReducer<T>, Assembler, ConvertUntaggedToJSPrimitiveOp, W, X, U, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), value);
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // DCHECK(smi_values_are31_bits());
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::int32_add_check_overflow_3::<T, EmitProjectionReducer<T>, Assembler, OverflowCheckedBinopOp, U>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConstOrV::<Word32, u32>::from_v(value), ConstOrV::<Word32, u32>::from_v(value));
        let ovf = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::projection::<
            1,
            Word32Pair,
            32,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            add,
        );
        rt::object!(ScopedVar<Number, Assembler>, result = ScopedVar::<Number, Assembler>::construct_v::<V>(this, index::V::<Number>::from_op_index(OpIndex::invalid())));
        {
            let mut state =
                rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>>();
            if AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), ConditionWithHint::new(ovf, BranchHint::False), &raw mut state) {
                // If it didn't overflow, the result is {2 * value} as pointer-sized
                // value.
                Var::assign::<_, V, List1, (), (), (), (), ()>(result as *mut Var<Number, Assembler>, index::V::<Number>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::bitcast_word32_to_smi::<T, EmitProjectionReducer<T>, Assembler, TaggedBitcastOp, W, X, U, Y>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::projection::<0, Word32Pair, 32>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), add))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
            }
            if AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state) {
                // Otherwise, call builtin, to convert to a HeapNumber.
                Var::assign::<_, V, List1, (), (), (), (), ()>(result as *mut Var<Number, Assembler>, index::V::<Number>::from_op_index(Self::call_builtin_word32::<T, U>(this, builtin::WasmInt32ToHeapNumber, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), &raw mut state);
        }
        Var::to_v::<V>(result as *const Var<Number, Assembler>)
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
        // DCHECK_IMPLIES(lazy_deopt_on_throw, !__ current_catch_block());
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor(
                <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                needs_frame_state,
            ),
            CanThrow::new(true),
            lazy_deopt_on_throw,
            <Assembler as GraphZone>::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<Assembler>,
            )),
            ptr::null(),
        );
        let call =
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as Call<AnyOrNone>>::call(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                V::<CallTarget>::from_v(callee),
                frame_state,
                vector_of_3::<_, Vector<OpIndex>, _>(args).to_vector(),
                descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base;
        if Signature::return_count(sig as *const Signature<CanonicalValueType>) == 1 {
            *returns.index(0) = call;
        } else if Signature::return_count(sig as *const Signature<CanonicalValueType>) > 1 {
            let mut i: u32 = 0;
            while (i as usize) < Signature::return_count(sig as *const Signature<CanonicalValueType>) {
                let type_ = Signature::get_return(sig as *const Signature<CanonicalValueType>, i as usize);
                *returns.index(i as usize) = AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
                >::projection_any(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<Assembler>,
                    )),
                    V::from_op_index(call),
                    i as u16,
                    WasmGraphBuilderBase::representation_for(this as *mut WasmGraphBuilderBase<Assembler>, type_.base),
                )
                .base;
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn convert_wasm_results_to_js<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        returns: Vector<OpIndex>,
        js_context: index::V<Context>,
    ) -> index::V<Object>
    where
        Assembler: Data + GraphZone + GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>:
            HeapConstant<Undefined> + LoadRootRegister + Load + SmiConstant + Call<AnyOrNone>,
        Self: ToJs,
        ReduceStoreContinuation<T>: ReduceWith11Args<U, V, W, (), (), X>,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<StoreOp> + WrapInTupleIfNeeded<ConstantOp>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, W, (), (), (), (), ()>,
    {
        if Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            index::V::<Object>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::load_root::<
                    { RootIndex::UndefinedValue as u16 },
                    Undefined,
                >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                ))),
            )
        } else if Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) == 1 {
            <Self as ToJs>::to_js(
                this,
                *returns.index(0),
                Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            // DCHECK(!is_inlining_into_js);
            let return_count = Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) as i32;
            let size = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>> as SmiConstant>::smi_constant(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), Smi::from_int(return_count));
            let jsval = index::V::<Object>::from_v(Self::build_call_allocate_js_array::<T, W>(
                this,
                index::V::from_v(size),
                index::V::from_v(js_context),
            ));
            let fixed_array = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<Assembler>,
                )),
                jsval.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(JSObject, elements) as i32,
            ));
            for i in 0..return_count {
                let value = <Self as ToJs>::to_js(
                    this,
                    *returns.index(i as usize),
                    Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, i as usize),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<Assembler, List1>>>>::store_fixed_array_element_i32::<T, U, V, W, X>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<Assembler>)), fixed_array, i, value, WriteBarrierKind::FullWriteBarrier, false);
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
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            &IterableToFixedArrayForWasmDescriptor::new() as *const IterableToFixedArrayForWasmDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: CanThrow = if bitand_4(properties, OperatorProperty::NoThrow).to_mask_type() != 0 {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ptr::null(),
        );
        let call_target = Self::get_target_for_builtin_call::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
        >(this, name);
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::from_v(call_target),
            initializer_list::of(&[args, args_2.base, args_3.base]),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    /// Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    /// range, otherwise falls through.
    #[inline]
    pub unsafe fn canonicalize_heap_number(
        this: *mut Self,
        input: V<HeapNumber>,
        done: *mut Label<LabelBase<false, Object>>,
    ) {
        rt::object!(
            Label<LabelBase_2<false>>,
            not_i31 = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_heap_number_value::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            LoadExternalPointerOp,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            input,
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Float64, f64>::from_v(float_value));
        let is_integral = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::float64_equal(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConstOrV::<Float64, f64>::from_v(float_value),
            ConstOrV::<Float64, f64>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConditionWithHint::new(is_integral, BranchHint::None),
            not_i31,
            rt::zeroed!(tuple_0),
        );
        // Check if value is -0.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(int_value), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                let is_minus_zero = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::float64_extract_high_word32::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ChangeOp, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Float64, f64>::from_v(float_value))), ConstOrV::new(0));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(is_minus_zero, BranchHint::None), not_i31, rt::zeroed!(tuple_0));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), done, &TupleV::<V<Object>>::from_value_2::<_, Smi>(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tag_smi_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(int_value))));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        // Check i31 range.
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConstOrV::new(INT31_MIN_VALUE as u32),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
                BranchHint::None,
            ),
            not_i31,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                    ConstOrV::new(INT31_MAX_VALUE as u32),
                ),
                BranchHint::None,
            ),
            not_i31,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, Smi>(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tag_smi_variable_reducer(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBool,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            not_i31,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    /// If the object is shared, jumps to `done` with `input`, otherwise falls back
    /// to `fallback`.
    #[inline]
    pub unsafe fn ensure_object_sharedness(
        this: *mut Self,
        input: V<HeapObject>,
        done: *mut Label<LabelBase<false, Object>>,
        fallback: *mut Label<LabelBase_2<false>>,
    ) {
        // Bail out for read-only objects.
        let lower32 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::bitcast_tagged_to_word_ptr::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        TaggedBitcastOp,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::from_v(input),
                    ),
                ),
            );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(lower32),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_2::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            ConstantOp,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32,
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(input),
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_page_flags::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            TaggedBitcastOp,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            input,
        );
        let page_flags = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(flags),
            ConstOrV::new(MemoryChunk::IN_SHARED_HEAP.to_mask_type()),
        );
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word64, usize>::from_v(page_flags), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), fallback, rt::zeroed!(tuple_0));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(input),
        );
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Float32> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_const_or_v::<f32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ConstantOp, ()>(this, ConstOrV::<Float32, f32>::from_v(V::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        value,
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                // get rid of this separate function, but I am not 100% sure whether that
                // is a valid optimization so we conservatively keep it.
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                    (),
                >(
                    result as *mut Var<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ConstOrV::<Float32, f32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::change_int32_to_float32::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            ChangeOp,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::untag_smi::<
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    TaggedBitcastOp,
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >,
                                    )),
                                    V::cast(value),
                                ),
                            ),
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            ) {
                // A a shared wasm object could flow here, but we don't need to mark it as
                // shared for TSAN purposes, because we already did so when it flowed into
                // JS.
                let map = Self::load_map::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(this, value);
                // TODO(thibaudm): Handle map packing.
                let is_heap_number =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_heap_number_map_2(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::from_v(map),
                    );
                if caller_frame_state.base.base.valid() {
                    // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                    // are not Smi or HeapNumber to avoid calling conversion builtins
                    // that may throw (crbug.com/498709150).
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::deoptimize_if_not_deoptimize_reason::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, DeoptimizeIfOp, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                    Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ConstantOp, ()>(result as *mut Var<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ConstOrV::<Float32, f32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_float64_to_float32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this, V::cast(value))))));
                } else {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                        if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(is_heap_number, BranchHint::True), &raw mut state) {
                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ConstantOp, ()>(result as *mut Var<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ConstOrV::<Float32, f32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_float64_to_float32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this, V::cast(value))))));
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        }
                        if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state) {
                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ConstantOp, ()>(result as *mut Var<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ConstOrV::<Float32, f32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_float64_to_float32(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<WasmTaggedToFloat64Descriptor, Object, Context, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, ()>(this, builtin::WasmTaggedToFloat64, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value, context)))));
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                }
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
            result as *const Var<Float32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float64(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Float64> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_const_or_v::<f64, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, (), (), (), (), ()>(this, ConstOrV::<Float64, f64>::from_v(V::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        value,
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    result as *mut Var<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::untag_smi::<
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    TaggedBitcastOp,
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >,
                                    )),
                                    V::cast(value),
                                ),
                            ),
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            ) {
                // A a shared wasm object could flow here, but we don't need to mark it as
                // shared for TSAN purposes, because we already did so when it flowed into
                // JS.
                let map = Self::load_map::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(this, value);
                // TODO(thibaudm): Handle map packing.
                let is_heap_number =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_heap_number_map_2(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::from_v(map),
                    );
                if caller_frame_state.base.base.valid() {
                    // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                    // are not Smi or HeapNumber to avoid calling conversion builtins
                    // that may throw (crbug.com/498709150).
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::deoptimize_if_not_deoptimize_reason::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, DeoptimizeIfOp, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                    Var::assign::<
                        _,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        List1,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        result as *mut Var<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            (),
                            (),
                            (),
                            (),
                        >(this, V::cast(value))),
                    );
                } else {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                        if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(is_heap_number, BranchHint::True), &raw mut state) {
                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, (), (), (), (), ()>(result as *mut Var<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this, V::cast(value))));
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        }
                        if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state) {
                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, (), (), (), (), ()>(result as *mut Var<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<WasmTaggedToFloat64Descriptor, Object, Context, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, ()>(this, builtin::WasmTaggedToFloat64, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), value, context)));
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                }
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
            result as *const Var<Float64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_int32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Word32> {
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
            return AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_js_primitive_to_word32_or_deopt_2::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, TruncateJSPrimitiveToWord32OrDeoptOp, GraphEmitter<StackBottom<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::cast(value), caller_frame_state.value(), ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, FeedbackSource::new());
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Word32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_const_or_v::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1>(this, ConstOrV::<Word32, u32>::from_v(V::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        value,
                    ),
                    BranchHint::True,
                ),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    result as *mut Var<Word32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::untag_smi::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            EmitProjectionReducer<
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            TaggedBitcastOp,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            V::cast(value),
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    result as *mut Var<Word32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ConstOrV::<Word32, u32>::from_op_index(Self::call_builtin::<
                        WasmTaggedNonSmiToInt32Descriptor,
                        Object,
                        Context,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                    >(
                        this,
                        builtin::WasmTaggedNonSmiToInt32,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        value,
                        context,
                    )),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
            result as *const Var<Word32, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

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
    pub unsafe fn from_js(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_int32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(Self::build_change_bigint_to_int64::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        this, input, context, caller_frame_state
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float64(this, input, context, caller_frame_state).base,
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
        // DCHECK_IMPLIES(caller_frame_state.valid(), type == wasm::WASM_EXTERN_REF);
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
            *(&raw mut t as *mut OpIndex).add(1) =
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::smi_constant(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    Smi::from_int(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t);
            return OptionalOpIndex::from_op_index(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    FunctionId::WasmJSToWasmObject,
                    inputs,
                    context,
                    CanThrow::new(true),
                ),
            );
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            type_error = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_smi = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_heap_number = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            unwrap_custom_map = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            check_sharedness = Label::<LabelBase<false, HeapObject>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        input,
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                if want_extern {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                        _,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        done,
                        &TupleV::from_value(input),
                    );
                } else if want_any || want_eq || want_i31 {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                        _,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        done,
                        &TupleV::from_value(input),
                    );
                } else {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        type_error,
                        rt::zeroed!(tuple_0),
                    );
                }
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_v(input), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<{ RootIndex::NullValue as u16 }, Null>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))), BranchHint::None), done, &TupleV::<V<Object>>::from_value(if type_.base.use_wasm_null() { V::<Object>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer_wasm_null(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)))) } else { input }));
        } else if want_any || want_extern {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::<MaybeObject>::from_v(input), V::<MaybeObject>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))), BranchHint::False), type_error, rt::zeroed!(tuple_0));
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
        } else if want_extern {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                check_sharedness,
                &TupleV::from_value(V::<HeapObject>::cast(input)),
            );
        } else if type_.base.has_index() {
            Self::build_check_indexed_struct_or_array::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(this, input, type_, done, type_error);
        } else {
            let map = Self::load_map::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(this, input);
            let instance_type = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_instance_type_field_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), map);
            if want_string {
                let is_str = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConditionWithHint::new(is_str, BranchHint::True),
                    done,
                    &TupleV::from_value(input),
                );
            }
            if want_struct || want_eq {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, *const TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::WASM_STRUCT_TYPE as u32)), BranchHint::None), check_sharedness, &TupleV::from_value(V::<HeapObject>::cast(input)));
            }
            if want_array || want_eq {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, *const TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::WASM_ARRAY_TYPE as u32)), BranchHint::None), check_sharedness, &TupleV::from_value(V::<HeapObject>::cast(input)));
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::HEAP_NUMBER_TYPE as u32)), BranchHint::None), process_heap_number, rt::zeroed!(tuple_0));
            }
            if V8_FLAGS.wasm_merged_descriptors.to_value() && (want_any || want_eq || want_struct) {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)), BranchHint::None), unwrap_custom_map, rt::zeroed!(tuple_0));
            }
            if want_any {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    check_sharedness,
                    &TupleV::from_value(V::<HeapObject>::cast(input)),
                );
            } else {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    type_error,
                    rt::zeroed!(tuple_0),
                );
            }
        }
        let is_bound_698 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                process_heap_number,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_698 {
            Self::canonicalize_heap_number(this, V::cast(input), done);
            if want_any {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    check_sharedness,
                    &TupleV::from_value(V::<HeapObject>::cast(input)),
                );
            } else {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    type_error,
                    rt::zeroed!(tuple_0),
                );
            }
        }
        let is_bound_707 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                unwrap_custom_map,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_707 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                check_sharedness,
                &TupleV::<V<HeapObject>>::from_value_2::<_, WasmCustomMap>(Self::unwrap_custom_map(this, input)),
            );
        }
        let (is_bound_711, heap_obj) =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBoolV<V<HeapObject>>,
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                check_sharedness,
                SourceLocation::current_if_debug(),
            )
            .parts();
        if is_bound_711 {
            if want_any || want_extern {
                if V8_FLAGS.wasm_shared.to_value() && *SharedFlag::to_ref(&type_.base.is_shared()) {
                    Self::ensure_object_sharedness(this, heap_obj, done, runtime);
                } else {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                        _,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        done,
                        &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj),
                    );
                }
            } else {
                Self::check_wasm_object_sharedness::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(this, heap_obj, type_, type_error);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    done,
                    &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj),
                );
            }
        }
        let is_bound_724 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                runtime,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *(&raw mut t_2 as *mut OpIndex) = input.base;
            *(&raw mut t_2 as *mut OpIndex).add(1) =
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::smi_constant(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    Smi::from_int(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t_2);
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime_by_pointer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                            WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            ),
                        ),
                        FunctionId::WasmJSToWasmObject,
                        inputs,
                        context,
                        CanThrow::new(true),
                    ),
                ),
            );
        }
        let is_bound_733 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                type_error,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_733 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                UnreachableOp,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )));
        }
        let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        OptionalOpIndex::from_op_index(result.base)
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
        while i < SmallVector::size(wasm_params) {
            *args.index(pos as usize) = Self::to_js(
                this,
                *SmallVector::index_mut(wasm_params, i),
                Signature::get_param(sig as *const Signature<CanonicalValueType>, i),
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
        >(this, V::from_v(callable_node));
        let flags = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            shared_function_info.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            offset_of!(SharedFunctionInfo, flags) as i32,
        );
        let strict_check = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConstOrV::<Word32, u32>::from_op_index(flags),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_2::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new_op_index(strict_check, BranchHint::None),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    strict_d as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    V::<Object>::from_v(undefined_node),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            ) {
                let context_map = Self::load_map::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(this, V::from_v(callee_context));
                let callee_native_context =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field::<
                        NativeContext,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        LoadExternalPointerOp,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::from_v(context_map),
                        &AccessBuilder::for_map_native_context(),
                    );
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    strict_d as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field::<
                        Object,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        LoadExternalPointerOp,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::from_v(callee_native_context),
                        &AccessBuilder::for_context_slot_known_pointer(ContextField::GLOBAL_PROXY_INDEX as usize),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
            strict_d as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn load_context_from_js_function(this: *mut Self, js_function: V<JSFunction>) -> V<Context> {
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field::<
            Context,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            LoadExternalPointerOp,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::from_v(js_function),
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
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            import_data.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmImportData, native_context) as i32,
        );
        let promise_ctor =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_op_index(native_context),
                ContextField::PROMISE_FUNCTION_INDEX as i32,
            )
            .base;
        let promise_resolve = WasmGraphBuilderBase::get_builtin_pointer_target::<List1>(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            builtin::PromiseResolve,
        );
        let resolve_call_desc = get_builtin_call_descriptor(
            builtin::PromiseResolve,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 16>, resolve_args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::of(&[promise_ctor, value.base, native_context]), rt::zeroed!(allocator<OpIndex>)));
        let promise = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
            AnyOrNone,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::from_op_index(promise_resolve),
            OptionalV::from_index_op_index(OpIndex::invalid()),
            vector_of::<_, OpIndex>(resolve_args).to_vector(),
            resolve_call_desc,
            OpEffects::new().can_call_anything(),
        )
        .base;
        let on_fulfilled =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                suspender.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmSuspenderObject, resume) as i32,
            ));
        let on_rejected =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                suspender.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmSuspenderObject, reject) as i32,
            ));
        let promise_then = WasmGraphBuilderBase::get_builtin_pointer_target::<List1>(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            builtin::PerformPromiseThen,
        );
        let then_call_desc = get_builtin_call_descriptor(
            builtin::PerformPromiseThen,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let isolate = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::IsolateAddress,
            ),
        );
        let promise_hook_flags =
            V::<Word32>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ConstOrV::<Word32, u32>::from_v(promise_hook_flags),
            ConstOrV::new(hook_mask),
        );
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, var_throwaway = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this, V::<Object>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::undefined_constant(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(needs_hook, BranchHint::False),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    var_throwaway as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    V::<Object>::from_op_index(
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            )),
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(
                                WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ),
                            ),
                            FunctionId::WasmSuspended,
                            initializer_list::of(&[promise, suspender.base]),
                            V::from_op_index(native_context),
                            CanThrow::new(true),
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::of(&[promise, on_fulfilled.base, on_rejected.base, Var::to_op_index::<List1>(var_throwaway as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>), native_context]), rt::zeroed!(allocator<OpIndex>)));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
            AnyOrNone,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::from_op_index(promise_then),
            OptionalV::from_index_op_index(OpIndex::invalid()),
            vector_of::<_, OpIndex>(args).to_vector(),
            then_call_desc,
            OpEffects::new().can_call_anything(),
        );
        let suspend = Self::get_target_for_builtin_call::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
        >(this, builtin::WasmSuspend)
        .base;
        let suspend_call_descriptor = get_builtin_call_descriptor(
            builtin::WasmSuspend,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, *old_sp, old_limit);
        let resolved = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<Object>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            V::from_op_index(suspend),
            initializer_list::of(&[suspender.base]),
            suspend_call_descriptor,
            OpEffects::new().can_call_anything(),
        );
        Var::assign::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            List1,
            (),
            (),
            (),
            (),
            (),
        >(
            old_sp_var as *mut Var<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ConstOrV::<Word64, usize>::from_v(WasmGraphBuilderBase::build_switch_to_the_central_stack::<
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
            >(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                old_limit,
            )),
        );
        Var::assign::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            List1,
            (),
            (),
            (),
            (),
            (),
        >(result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, resolved);
        *old_sp =
            Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
                old_sp_var as *const Var<Word64, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            );
        Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
            result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn build_multi_return_fixed_array_from_iterable(
        this: *mut Self,
        iterable: OpIndex,
        context: V<Context>,
    ) -> V<FixedArray> {
        let length = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::smi_constant(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            Smi::from_intptr(Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) as isize),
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
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    TaggedBitcastOp,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_op_index(value),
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
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
        let internal = V::<WasmInternalFunction>::cast(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_protected_pointer_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(function_data),
                LoadOpKind::tagged_base().immutable(),
                offset_of!(WasmFunctionData, protected_internal) as i32,
            ),
        );
        let code_pointer =
            V::<Word32>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                internal.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::uint32(),
                offset_of!(WasmInternalFunction, call_target) as i32,
            ));
        let entry_size_log2: usize = 4;
        V::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_optional_op_index_op_index::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
                (),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                LoadOp,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ExternalReference::wasm_code_pointer_table(),
                ),
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::change_uint32_to_uint_ptr(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
        if !FlagValues::DEBUG_CODE.to_value() {
            return;
        }
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(condition, BranchHint::None),
                &raw mut state,
            ) {
                let message_id =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::number_constant_f64::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        abort_reason as i32 as f64,
                    );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::Abort, initializer_list::of(&[message_id.base]), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::no_context_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))), CanThrow::new(true));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
    }

    pub unsafe fn build_to_js_function_ref(this: *mut Self, ret_: V<WasmFuncRef>, context: V<Context>) -> V<Object> {
        let internal = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::load_internal_function_from_func_ref::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), (), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ConstantOp>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ret_, LoadOpKind::tagged_base().immutable());
        let maybe_external =
            V::<Object>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                internal.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmInternalFunction, external) as i32,
            ));
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::<MaybeObject>::from_v(maybe_external), V::<MaybeObject>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer_undefined_value(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))), BranchHint::None), &raw mut state) {
                Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, (), (), (), (), ()>(result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V::<Object>::from_op_index(Self::call_builtin::<WasmInternalFunctionCreateExternalDescriptor, WasmInternalFunction, Context, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, ()>(this, builtin::WasmInternalFunctionCreateExternal, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), internal, context)));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    List1,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    maybe_external,
                );
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(
            result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    pub unsafe fn to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return V::from_v(Self::build_change_int32_to_number::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                        (),
                    >(this, V::from_op_index(ret_)));
                }
                numeric_kind::I64 => return V::from_v(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::build_change_int64_to_bigint::<
                    List1,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                >(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    V::from_op_index(ret_),
                    StubCallMode::CallBuiltinPointer,
                )),
                numeric_kind::F32 => {
                    return V::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat32ToNumberDescriptor,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                    >(
                        this,
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return V::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat64ToTaggedDescriptor,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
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
                rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                    if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::<MaybeObject>::from_op_index(ret_), V::<MaybeObject>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer_wasm_null(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))), BranchHint::None), &raw mut state) {
                        Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, (), (), (), (), ()>(result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V::<Object>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<{ RootIndex::NullValue as u16 }, Null>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)))));
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state) {
                        Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, List1, (), (), (), (), ()>(result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Self::build_to_js_function_ref(this, V::cast_op_index(ret_), context));
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                }
                return Var::to_v::<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >(
                    result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                );
            } else {
                // Non-nullable funcref.
                return Self::build_to_js_function_ref(this, V::cast_op_index(ret_), context);
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
                { RootIndex::NullValue as u16 },
                Null,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                SelectLoweringReducerGraphEmitter,
            >(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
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
            || (*SharedFlag::to_ref(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(get_type_canonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        V::from_op_index(ret_),
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_),
            );
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_op_index(ret_), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<{ RootIndex::WasmNull as u16 }, WasmNull>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))))), BranchHint::None), done, &TupleV::<V<Object>>::from_value_2::<_, Null>(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)))));
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_instance_type_field_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_map_field::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, LoadExternalPointerOp, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_op_index(ret_), SharedFlag::new(false)));
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::uint32_less_than(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        instance_types::FIRST_NONSTRING_TYPE as i32,
                    ),
                ),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(is_string, BranchHint::None),
                runtime,
                rt::zeroed!(tuple_0),
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if V8_FLAGS.wasm_merged_descriptors.to_value() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), BranchHint::None), done, &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::from_op_index(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ret_,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(WasmCustomMap, js_wrapper) as i32,
                ),
            );
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_v(maybe_wrapper), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<{ RootIndex::NullValue as u16 }, Null>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)))));
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                ConditionWithHint::new(no_wrapper, BranchHint::False),
                runtime,
                rt::zeroed!(tuple_0),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_),
            );
        }
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBool,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), done, &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime_by_pointer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmWasmToJSObject, initializer_list::of(&[ret_]), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::no_context_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>))), CanThrow::new(true))));
        let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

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
        // DCHECK_NOT_NULL(__ data()->isolate());
        // All parameters are set if and only if we are inlining the wrapper.
        // DCHECK_EQ(is_inlining_into_js, !inlined_internal_function.is_null());
        // DCHECK_EQ(is_inlining_into_js, js_context.valid());
        // DCHECK_EQ(is_inlining_into_js, lazy_frame_state.valid());
        // DCHECK_IMPLIES(!is_inlining_into_js, arguments.empty());
        // DCHECK_IMPLIES(!is_inlining_into_js, !lazy_deopt_on_throw);
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count = Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>) as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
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
                *SmallVector::index_mut(params, i as usize) = *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), Linkage::JS_CALL_CLOSURE_PARAM_INDEX, RegisterRepresentation::tagged(), ptr::null()));
            js_context = V::<Context>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)), RegisterRepresentation::tagged(), ptr::null()));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *SmallVector::index_mut(params, i as usize) = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), i + param_offset, RegisterRepresentation::tagged(), ptr::null());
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
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                UnreachableOp,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            // DCHECK(js_closure.valid());
            let sfi = Self::load_shared_function_info::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(this, V::from_v(js_closure));
            let function_data = V::<WasmFunctionData>::cast(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    LoadTrustedPointerOp,
                    (),
                    (),
                    (),
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_v(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ),
            );
            internal = OptionalV::from_v(V::<WasmInternalFunction>::cast(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_protected_pointer_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_v(function_data),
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
            let arg = Self::from_js(
                this,
                V::from_op_index(*SmallVector::index_mut(params, i as usize)),
                js_context,
                Signature::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize),
                caller_frame_state,
            );
            if !arg.has_value() {
                // DCHECK(__ generating_unreachable_operations());
                return V::from_op_index(OpIndex::invalid());
            }
            *SmallVector::index_mut(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            // DCHECK_EQ(is_inlining_into_js, !internal.has_value());
            let pair { first: target, second: implicit_arg } = if (*this).is_inlining_into_js {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg_direct_handle::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, DirectHandle::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, internal.value())
            };
            *SmallVector::index_mut(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig,
                target,
                vector_of(args),
                vector_of(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v(Self::convert_wasm_results_to_js::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(this, vector_of(returns), js_context))
    }

    /// Overload for the "regular" non-inlined compiled JS-to-Wasm wrapper.
    pub unsafe fn build_js_to_wasm_wrapper(this: *mut Self) {
        // DCHECK(!is_inlining_into_js);
        let result = Self::build_js_to_wasm_wrapper_with_inlined_internal_function(
            this,
            Handle::new(),
            V::from_op_index(OpIndex::invalid()),
            ConstVector::new(),
            OptionalV::new(),
            LazyDeoptOnThrow::new(false),
            OptionalV::from_index_op_index(OpIndex::invalid()),
        );
        if result.base.valid() {
            // Invalid signature.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
        // DCHECK_NULL(__ data()->isolate());
        let wasm_count = Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>) as i32;
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let ref_ =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                ptr::null(),
            );
        for i in 0..wasm_count {
            let rep = WasmGraphBuilderBase::representation_for(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                Signature::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize).base,
            );
            *SmallVector::index_mut(wasm_params, i as usize) = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 1 + i, rep, ptr::null());
        }
        let native_context =
            V::<Context>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).base.zone,
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                native_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                UnreachableOp,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )));
            return;
        }
        let pair { first: mut old_sp, second: old_limit } =
            WasmGraphBuilderBase::build_switch_to_the_central_stack_if_needed::<
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
            >(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>);
        let mut suspender = OpIndex::invalid();
        if matches!(suspend, Suspend::Suspend) {
            {
                suspender = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            if V8_FLAGS.stress_wasm_stack_switching.to_value() {
                let for_stress_testing = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_op_index(suspender), offset_of!(WasmSuspenderObject, resume) as i32)), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)))));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                    if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(for_stress_testing, BranchHint::None), &raw mut state) {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::new(), native_context, CanThrow::new(true));
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, UnreachableOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)));
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
                }
            }
            // If {old_sp} is null, it must be that we were on the central stack
            // before entering the wasm-to-js wrapper, which means that there are JS
            // frames in the current suspender. JS frames cannot be suspended, so
            // trap.
            let active_stack_has_js_frames = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0)), ConstOrV::<Word64, usize>::from_v(old_sp)).base;
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ConditionWithHint::new_op_index(active_stack_has_js_frames, BranchHint::None),
                    &raw mut state,
                ) {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(
                            WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            ),
                        ),
                        FunctionId::ThrowWasmJSPISuspendError,
                        initializer_list::new(),
                        native_context,
                        CanThrow::new(true),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        UnreachableOp,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )));
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    &raw mut state,
                );
            }
            if V8_FLAGS.wasm_wasmfx.to_value() {
                // Also check that potential inactive WasmFX stacks don't contain host
                // frames.
                let isolate = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    IsolateFieldId::IsolateAddress,
                );
                let mut sig = rt::room!(FixedSizeSignature<MachineType, 1, 1, 2>);
                {
                    let mut t_2 = rt::room!(FixedSizeSignature<MachineType, 1, 0, 1>);
                    FixedSizeSignature0::returns(&raw mut t_2, MachineType::Int32());
                    FixedSizeSignature::params_with_param_type_2(&raw mut sig, &raw mut t_2, MachineType::Pointer());
                }
                let has_js_frames = WasmGraphBuilderBase::call_c_initializer_list::<List1>(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    &raw mut sig as *const MachineSignature,
                    ExternalReference::wasm_suspender_has_js_frames(),
                    initializer_list::of(&[isolate]),
                );
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                    if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new_op_index(has_js_frames, BranchHint::None), &raw mut state) {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::new(), native_context, CanThrow::new(true));
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, UnreachableOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)));
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        &raw mut state,
                    );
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
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
                if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_pointer_greater_than(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), stack_limit, StackCheckKind::Wasm), BranchHint::True), &raw mut state) {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::wasm_call_runtime::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowStackOverflow, initializer_list::new(), native_context, CanThrow::new(true));
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, UnreachableOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)));
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    &raw mut state,
                );
            }
        }
        let undefined_node = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
            { RootIndex::UndefinedValue as u16 },
            Undefined,
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
        // 5 extra arguments: receiver, new target, arg count, dispatch handle and
        // context.
        let has_dispatch_handle: bool = if matches!(kind, ImportCallKind::UseCallBuiltin) { false } else { true };
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(pushed_count.wrapping_add(4).wrapping_add(if has_dispatch_handle { 1 } else { 0 }) as usize, rt::zeroed!(allocator<OpIndex>)));
        let _cmp = cmp_lt_impl_lhs_u16(SmallVector::size(args), u16::MAX);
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
                vector_of(args),
                pos,
                {
                    SmallVector::construct_copy::<{ INLINE_SIZE_16 }>(t_2.p(), wasm_params);
                    t_2.live()
                },
                (*this).sig,
                native_context,
            );
        }
        for _ in wasm_count..expected_arity {
            *SmallVector::index_mut(args, pos as usize) = undefined_node.base;
            pos = pos.wrapping_add(1);
        }
        let callable_node = V::<JSFunction>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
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
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ptr::null(),
                );
                let callee_context = Self::load_context_from_js_function(this, callable_node);
                // Determine receiver at runtime.
                *SmallVector::index_mut(args, 0) =
                    Self::build_receiver_node(this, callable_node, callee_context, undefined_node).base;
                // DCHECK_EQ(pos, pushed_count + 1);
                *SmallVector::index_mut(args, pos as usize) = undefined_node.base;
                pos = pos.wrapping_add(1); // new target
                *SmallVector::index_mut(args, pos as usize) =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        js_parameter_count(wasm_count),
                    )
                    .base;
                pos = pos.wrapping_add(1); // argument count
                *SmallVector::index_mut(args, pos as usize) =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_2::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        *JSDispatchHandle::value(PLACEHOLDER_DISPATCH_HANDLE_STATIC.p()),
                    )
                    .base;
                pos = pos.wrapping_add(1);
                *SmallVector::index_mut(args, pos as usize) = callee_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_v(callable_node),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    vector_of::<_, OpIndex>(args).to_vector(),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                )
                .base
            }
            ImportCallKind::UseCallBuiltin => {
                // DCHECK_EQ(expected_arity, wasm_count);
                let target = WasmGraphBuilderBase::get_builtin_pointer_target::<List1>(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    builtin::Call_ReceiverIsAny,
                );
                *SmallVector::index_mut(args, 0) = callable_node.base;
                *SmallVector::index_mut(args, 1) =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        js_parameter_count(wasm_count),
                    )
                    .base;
                *SmallVector::index_mut(args, 2) = undefined_node.base;
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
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
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    ptr::null(),
                );
                // The native_context is sufficient here, because all kind of callables
                // which depend on the context provide their own context. The context
                // here is only needed if the target is a constructor to throw a
                // type_error, if the target is a native function, or if the target is a
                // callable JSObject, which can only be constructed by the runtime.
                *SmallVector::index_mut(args, pos as usize) = native_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_op_index(target),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    vector_of::<_, OpIndex>(args).to_vector(),
                    ts_call_descriptor,
                    OpEffects::new().can_call_anything(),
                )
                .base
            }
            _ => unimplemented!(),
        };
        // DCHECK(call.valid());
        if matches!(suspend, Suspend::Suspend) {
            // DCHECK_IMPLIES(!suspender.valid(), __ generating_unreachable_operations());
            call = Self::build_suspend(
                this,
                V::from_op_index(call),
                V::from_op_index(ref_),
                V::from_op_index(suspender),
                &raw mut old_sp,
                old_limit,
            )
            .base;
        }
        // Convert the return value(s) back.
        let mut val = OpIndex::new();
        rt::object!(SmallVector<OpIndex, 8>, wasm_values = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        if Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            val = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
            )
            .base;
        } else if Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) == 1 {
            let from_js_val = Self::from_js(
                this,
                V::from_op_index(call),
                native_context,
                Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                OptionalV::new(),
            );
            if !from_js_val.has_value() {
                return;
            }
            val = from_js_val.value();
        } else {
            let fixed_array = Self::build_multi_return_fixed_array_from_iterable(this, call, native_context);
            SmallVector::resize_2(
                wasm_values,
                Signature::return_count((*this).sig as *const Signature<CanonicalValueType>),
            );
            let mut i: u32 = 0;
            while (i as usize) < Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) {
                let from_js_val = Self::from_js(
                    this,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_fixed_array_element(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        fixed_array,
                        i as i32,
                    ),
                    native_context,
                    Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, i as usize),
                    OptionalV::new(),
                );
                if !from_js_val.has_value() {
                    // DCHECK(__ generating_unreachable_operations());
                    return;
                }
                *SmallVector::index_mut(wasm_values, i as usize) = from_js_val.value();
                i = i.wrapping_add(1);
            }
        }
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp, old_limit);
        if Signature::return_count((*this).sig as *const Signature<CanonicalValueType>) <= 1 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                val,
            );
        } else {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return_word32_word32::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                ),
                vector_of::<_, OpIndex>(wasm_values).to_vector(),
            );
        }
    }

    pub unsafe fn build_wasm_stack_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let stack_metadata = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::word_ptr(),
                ptr::null(),
            ),
        );
        let mut arg_buffer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                1,
                RegisterRepresentation::word_ptr(),
                ptr::null(),
            ),
        );
        let func_ref = V::<WasmFuncRef>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::has_instance_type::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(func_ref),
                instance_types::WASM_FUNC_REF_TYPE,
                SharedFlag::new(false),
            ),
            AbortReason::UnexpectedInstanceType,
        );
        let pair { first: target, second: instance } = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::load_internal_function_from_func_ref::<List1, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), (), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, ConstantOp>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, func_ref, LoadOpKind::tagged_base().immutable()));
        let mut args = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            1usize.wrapping_add(Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>)),
        );
        *args.index(0) = instance.base;
        // Unpack continuation params.
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::parameters((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef::new(&WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
                this_: this,
                args: &raw mut args,
                arg_buffer: &raw mut arg_buffer,
            }),
        );
        let mut returns = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            Signature::return_count((*this).sig as *const Signature<CanonicalValueType>),
        );
        Self::build_call_wasm_from_wrapper(
            this,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            (*this).sig,
            target,
            args,
            returns,
            OptionalV::new(),
            LazyDeoptOnThrow::new(false),
        );
        let pair { first: size, second: alignment } =
            get_buffer_size_and_alignment_for(Signature::returns((*this).sig as *const Signature<CanonicalValueType>));
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            size,
            (2 * SYSTEM_POINTER_SIZE).max(alignment),
            false,
        )
        .base;
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::returns((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef::new(&WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
                this_: this,
                result_buffer: &raw mut result_buffer,
                returns: &raw mut returns,
            }),
        );
        Self::call_builtin_op_index::<
            WasmFXReturnDescriptor,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
        >(
            this,
            builtin::WasmFXReturn,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            result_buffer,
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            UnreachableOp,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
    }

    pub unsafe fn build_capi_call_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 8>, incoming_params = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        // Instance.
        SmallVector::push_back(
            incoming_params,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                ptr::null(),
            ),
        );
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>) as i32 {
            SmallVector::push_back(incoming_params, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), i + 1, WasmGraphBuilderBase::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize).base), ptr::null()));
            i += 1;
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range = Signature::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            param_bytes = param_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = Signature::returns((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let stack_slot_bytes = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 { AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0) } else { AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), stack_slot_bytes, DOUBLE_ALIGNMENT as i32, false) }).base;
        let mut offset: i32 = 0;
        {
            let mut i: usize = 0;
            while i < Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>) {
                let type_ = Signature::get_param((*this).sig as *const Signature<CanonicalValueType>, i);
                // Start from the parameter with index 1 to drop the instance_node.
                Self::safe_store(this, offset, type_, values, *SmallVector::index_mut(incoming_params, i + 1));
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
                i += 1;
            }
        }
        let function_node =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_op_index(*SmallVector::index_mut(incoming_params, 0)),
                offset_of!(WasmImportData, callable) as i32,
            );
        let shared = V::<HeapObject>::from_v(Self::load_shared_function_info::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(this, function_node));
        let function_data = V::<WasmFunctionData>::cast(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                LoadTrustedPointerOp,
                (),
                (),
                (),
                (),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(function_data),
                offset_of!(WasmCapiFunctionData, embedder_data) as i32,
            );
        let c_entry_fp = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::CEntryFP,
            ),
        );
        let fp_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::frame_pointer::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            FrameConstantOp,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )))
        .base;
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            FixedSizeSignature0::returns(&raw mut t, MachineType::Pointer());
            FixedSizeSignature::params_with_2_param_types_2(
                &raw mut host_sig,
                &raw mut t,
                MachineType::AnyTagged(),
                MachineType::Pointer(),
            );
        }
        let return_value = WasmGraphBuilderBase::call_c_op_index::<List1>(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            &raw mut host_sig as *const MachineSignature,
            call_target.base,
            initializer_list::of(&[host_data_foreign.base, values]),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
            if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word64, usize>::from_op_index(return_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0))), BranchHint::None), &raw mut state) {
                let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                let call_descriptor = Linkage::get_stub_call_descriptor(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw const interface_descriptor.base.base, StaticCallInterfaceDescriptor::<WasmRethrowExplicitContextDescriptor>::get_stack_parameter_count::<5, FirstInvalidRegisterHelper<5, 1>, FirstInvalidRegisterHelper<5, 2>, 2, FirstInvalidRegisterHelper<5, 3>, 3, FirstInvalidRegisterHelper<5, 4>, 4, FirstInvalidRegisterHelper_2<5>, 5, (), 0, StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>, { WasmRethrowExplicitContextDescriptor::MAX_REGISTER_PARAMS }>(), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), StubCallMode::CallBuiltinPointer);
                let ts_call_descriptor = TSCallDescriptor::create(call_descriptor, CanThrow::new(true), LazyDeoptOnThrow::new(false), AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ptr::null());
                let rethrow_call_target = Self::get_target_for_builtin_call::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, ()>(this, builtin::WasmRethrowExplicitContext).base;
                let context = V::<Context>::from_op_index(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), *SmallVector::index_mut(incoming_params, 0), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_pointer(), offset_of!(WasmImportData, native_context) as i32));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<AnyOrNone>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), V::from_op_index(rethrow_call_target), initializer_list::of(&[return_value, context.base]), ts_call_descriptor, OpEffects::new().can_call_anything());
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, UnreachableOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)));
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                &raw mut state,
            );
        }
        // DCHECK_LT(sig->return_count(), wasm::V8_MAX_WASM_FUNCTION_RETURNS);
        let return_count = Signature::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 0 {
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
                let type_ = Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = Self::safe_load(this, values, offset, type_);
                *SmallVector::index_mut(returns, i) = val;
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return_word32_word32::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    0,
                ),
                vector_of::<_, OpIndex>(returns).to_vector(),
            );
        }
    }

    pub unsafe fn build_c_wasm_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let code_entry = V::<Word32>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::CodeEntry as i32,
                RegisterRepresentation::word32(),
                ptr::null(),
            ),
        );
        let object_ref = V::<Object>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::ObjectRef as i32,
                RegisterRepresentation::tagged(),
                ptr::null(),
            ),
        );
        let arg_buffer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::ArgumentsBuffer as i32,
                RegisterRepresentation::word_ptr(),
                ptr::null(),
            ),
        );
        let c_entry_fp = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                CWasmEntryParameters::CEntryFp as i32,
                RegisterRepresentation::word_ptr(),
                ptr::null(),
            ),
        );
        let fp_value = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::frame_pointer::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            FrameConstantOp,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
        let wasm_arg_count = Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_arg_count.wrapping_add(1), rt::zeroed!(allocator<OpIndex>))); // +1 for instance.
        let mut pos: usize = 0;
        let instance_data = V::<WasmTrustedInstanceData>::cast(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_trusted_pointer::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                LoadTrustedPointerOp,
                (),
                (),
                (),
                (),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::cast(object_ref),
                LoadOpKind::tagged_base().immutable(),
                CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
                offset_of!(WasmInstanceObject, trusted_data) as i32,
            ),
        );
        *SmallVector::index_mut(args, pos) = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range = Signature::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            *SmallVector::index_mut(args, pos) = Self::safe_load(this, arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                false,
            ),
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            ptr::null(),
        );
        let catch_block =
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ));
        let call: OpIndex = {
            let _scope = rt::scoped(CatchScopeImpl::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::new(
                WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ),
                catch_block,
            ));
            let frame_state = OptionalV::<LazyFrameState>::nullopt();
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                AnyOrNone,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(code_entry),
                frame_state,
                vector_of::<_, OpIndex>(args).to_vector(),
                descriptor,
                OpEffects::new().can_call_anything(),
            )
            .base
        };
        // Handle success: store the return value(s).
        let return_count = Signature::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 1 {
            Self::safe_store(
                this,
                0,
                Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                arg_buffer.base,
                call,
            );
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ = Signature::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection_any(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_op_index(call),
                    i as u16,
                    WasmGraphBuilderBase::representation_for(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        type_.base,
                    ),
                )
                .base;
                Self::safe_store(this, offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
        }
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::int_ptr_constant_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), 0).base);
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            catch_block,
        );
        let exception = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::catch_block_begin_3(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            exception.base,
        );
    }

    pub unsafe fn build_js_fast_api_call_wrapper(this: *mut Self, callable: DirectHandle<JSReceiver>) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let import_data = V::<WasmImportData>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                0,
                RegisterRepresentation::tagged(),
                ptr::null(),
            ),
        );
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        {
            let mut i: usize = 0;
            while i < Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>) {
                SmallVector::push_back(wasm_params, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::parameter_register_representation::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), (i + 1) as i32, WasmGraphBuilderBase::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::get_param((*this).sig as *const Signature<CanonicalValueType>, i).base), ptr::null()));
                i += 1;
            }
        }
        let native_context =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<NativeContext>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(import_data),
                offset_of!(WasmImportData, native_context) as i32,
            );
        let context_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                IsolateFieldId::Context,
            ),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            context_address.base,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::bitcast_heap_object_to_word_ptr::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                TaggedBitcastOp,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(native_context),
            )
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        let callable_node =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<JSReceiver>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(import_data),
                offset_of!(WasmImportData, callable) as i32,
            );
        let target: Tagged<JSFunction>;
        let target_node: V<JSFunction>;
        let receiver_node: V<Object>;
        if is_js_bound_function_heap_object(callable.deref().base) {
            {
                target = cast::<JSFunction, JSCallable, _, Tagged<JSFunction>>(JSBoundFunction::bound_target_function(
                    cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(callable)
                        .arrow()
                        .arrow()
                        .arrow(),
                ));
            }
            {
                target_node = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<
                    JSFunction,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_v(callable_node),
                    offset_of!(JSBoundFunction, bound_target_function) as i32,
                );
            }
            receiver_node =
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    V::from_v(callable_node),
                    offset_of!(JSBoundFunction, bound_this) as i32,
                );
        } else {
            target = cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(callable.deref());
            target_node = V::<JSFunction>::cast(callable_node);
            receiver_node = V::<Object>::from_v(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
                    { RootIndex::UndefinedValue as u16 },
                    Undefined,
                >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
                V8_FLAGS.wasm_unsafe_fast_api_wrapper.to_value(),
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
        >(this, V::from_v(target_node));
        let function_template_info =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<
                FunctionTemplateInfo,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(shared_function_info),
                offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
            );
        let api_data_argument =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_tagged_field::<Object>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_v(function_template_info),
                offset_of!(FunctionTemplateInfo, callback_data) as i32,
            );
        let call_function = FastApiCallFunction { address: c_function.address, signature: c_function.signature };
        let pair { first: old_sp, second: old_limit } =
            WasmGraphBuilderBase::build_switch_to_the_central_stack_if_needed::<
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
            >(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        let mut i: u32 = 0;
        while i < (*c_function.signature).argument_count() {
            if i == 0 {
                SmallVector::push_back(args, receiver_node.base);
            } else {
                SmallVector::push_back(args, *SmallVector::index_mut(wasm_params, (i - 1) as usize));
            }
            i += 1;
        }
        let params = FastApiCallParameters::create(
            call_function,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        // It doesn't really matter what we put into {out_reps}, because we have the
        // FastApiCallLoweringReducer in the assembler stack, and it lowers the node
        // on the fly while ignoring the {out_reps} parameter.
        rt::object!(SmallVector<RegisterRepresentation, 2>, out_reps = <SmallVector<RegisterRepresentation, 2>>::construct::<{ INLINE_SIZE_2 }>());
        SmallVector::push_back(out_reps, RegisterRepresentation::word32());
        let return_type = *CFunctionInfo::return_info(c_function.signature);
        SmallVector::push_back(
            out_reps,
            RegisterRepresentation::from_c_type_info(
                return_type,
                (*(*params).c_signature()).get_int64_representation(),
            ),
        );
        let fast_call_result = V::<Tuple<Word32, Any>>::from_op_index(
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::fast_api_call(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                V::from_op_index(OpIndex::invalid()),
                api_data_argument,
                V::from_v(native_context),
                vector_of::<_, OpIndex>(args).to_vector(),
                params,
                vector_of::<_, RegisterRepresentation>(out_reps).to_vector(),
            ),
        );
        // Projection<0> indicates parameter conversion errors. For Wasm, we only
        // choose to use Fast API Calls when parameter conversion cannot fail, so
        // we don't need to check for that here.
        if FlagValues::DEBUG_CODE.to_value() {
            let success = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection::<0, _, 32>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                fast_call_result,
            );
            let failure = FastApiCallOp::FAILURE_VALUE;
            {
                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerFastApiCallLoweringReducer);
                if AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), ConstOrV::<Word32, u32>::from_v(success), ConstOrV::<Word32, u32>::new(failure)), BranchHint::False), &raw mut state) {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, UnreachableOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)));
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw mut state);
                }
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    &raw mut state,
                );
            }
        }
        let value =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::projection_tuple::<1, _, _, Any>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                fast_call_result,
                *SmallVector::back_mut(out_reps),
            )
            .base;
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp, old_limit);
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::return__2::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            value,
        );
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn canonicalize_heap_number(
        this: *mut Self,
        input: V<HeapNumber>,
        done: *mut Label<LabelBase<false, Object>>,
    ) {
        rt::object!(
            Label<LabelBase_2<false>>,
            not_i31 = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = AssemblerOpInterfaceWasmInJSInliningReducer::load_heap_number_value::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            AssemblerWasmInJSInliningReducer,
            LoadExternalPointerOp,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            WasmInJSInliningReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            input,
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterfaceWasmInJSInliningReducer::truncate_float64_to_int32_overflow_undefined_2(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConstOrV::<Float64, f64>::from_v(float_value),
        );
        let is_integral = AssemblerOpInterfaceWasmInJSInliningReducer::float64_equal(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConstOrV::<Float64, f64>::from_v(float_value),
            ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float64(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(int_value),
            )),
        );
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConditionWithHint::new(is_integral, BranchHint::None),
            not_i31,
            rt::zeroed!(tuple_0),
        );
        // Check if value is -0.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal_value_numbering_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v(int_value),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                let is_minus_zero = AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::float64_extract_high_word32::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                            AssemblerWasmInJSInliningReducer,
                            ChangeOp,
                            AssemblerWasmInJSInliningReducer,
                            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                            WasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Float64, f64>::from_v(float_value),
                        ),
                    ),
                    ConstOrV::new(0),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(is_minus_zero, BranchHint::None),
                    not_i31,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    done,
                    &TupleV::<V<Object>>::from_value_2::<_, Smi>(
                        AssemblerOpInterfaceWasmInJSInliningReducer::tag_smi_value_numbering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(int_value),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            );
        }
        // Check i31 range.
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConstOrV::new(INT31_MIN_VALUE as u32),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
                BranchHint::None,
            ),
            not_i31,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                    ConstOrV::new(INT31_MAX_VALUE as u32),
                ),
                BranchHint::None,
            ),
            not_i31,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, Smi>(
                AssemblerOpInterfaceWasmInJSInliningReducer::tag_smi_value_numbering_reducer(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            not_i31,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    #[inline]
    pub unsafe fn ensure_object_sharedness(
        this: *mut Self,
        input: V<HeapObject>,
        done: *mut Label<LabelBase<false, Object>>,
        fallback: *mut Label<LabelBase_2<false>>,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterfaceWasmInJSInliningReducer::truncate_word_ptr_to_word32(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_tagged_to_word_ptr::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    TaggedBitcastOp,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    V::from_v(input),
                ),
            ),
        );
        goto_if!(
            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                    )),
                    ConstOrV::<Word32, u32>::from_v(lower32),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_2::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        ConstantOp,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                        )),
                        CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32
                    ))
                ),
                BranchHint::None
            ),
            done,
            input,
            HeapObject
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterfaceWasmInJSInliningReducer::load_page_flags::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            AssemblerWasmInJSInliningReducer,
            TaggedBitcastOp,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            WasmInJSInliningReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            input,
        );
        let page_flags = AssemblerOpInterfaceWasmInJSInliningReducer::word_ptr_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConstOrV::<Word64, usize>::from_v(flags),
            ConstOrV::new(MemoryChunk::IN_SHARED_HEAP.to_mask_type()),
        );
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmInJSInliningReducer::word_ptr_equal_simplified_optimization_reducer(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConstOrV::<Word64, usize>::from_v(page_flags),
                    ConstOrV::<Word64, usize>::new(0),
                ),
                BranchHint::False,
            ),
            fallback,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(input),
        );
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Float32> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float32, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Float32, AssemblerWasmInJSInliningReducer>::construct_const_or_v::<f32, WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, ConstantOp, WasmInJSInliningReducer>(this, ConstOrV::<Float32, f32>::from_v(V::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        value,
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                // get rid of this separate function, but I am not 100% sure whether that
                // is a valid optimization so we conservatively keep it.
                Var::assign::<
                    _,
                    WasmInJSInliningReducer,
                    List1,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    ConstantOp,
                    WasmInJSInliningReducer,
                >(
                    result as *mut Var<Float32, AssemblerWasmInJSInliningReducer>,
                    ConstOrV::<Float32, f32>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float32::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                            AssemblerWasmInJSInliningReducer,
                            ChangeOp,
                            AssemblerWasmInJSInliningReducer,
                            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                            WasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::untag_smi::<
                                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                >,
                                AssemblerWasmInJSInliningReducer,
                                TaggedBitcastOp,
                                AssemblerWasmInJSInliningReducer,
                                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                WasmInJSInliningReducer,
                                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                V::cast(value),
                            )),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            ) {
                // A a shared wasm object could flow here, but we don't need to mark it as
                // shared for TSAN purposes, because we already did so when it flowed into
                // JS.
                let map = Self::load_map::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                >(this, value);
                // TODO(thibaudm): Handle map packing.
                let is_heap_number = AssemblerOpInterfaceWasmInJSInliningReducer::is_heap_number_map_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    V::from_v(map),
                );
                if caller_frame_state.base.base.valid() {
                    // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                    // are not Smi or HeapNumber to avoid calling conversion builtins
                    // that may throw (crbug.com/498709150).
                    AssemblerOpInterfaceWasmInJSInliningReducer::deoptimize_if_not_deoptimize_reason::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        DeoptimizeIfOp,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        WasmInJSInliningReducer,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        is_heap_number,
                        caller_frame_state.value(),
                        DeoptimizeReason::NotANumber,
                        &FeedbackSource::new(),
                    );
                    Var::assign::<
                        _,
                        WasmInJSInliningReducer,
                        List1,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        ConstantOp,
                        WasmInJSInliningReducer,
                    >(
                        result as *mut Var<Float32, AssemblerWasmInJSInliningReducer>,
                        ConstOrV::<Float32, f32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::truncate_float64_to_float32(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    AssemblerWasmInJSInliningReducer,
                                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                    WasmInJSInliningReducer,
                                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                                >(
                                    this, V::cast(value)
                                )),
                            ),
                        ),
                    );
                } else {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
                        if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConditionWithHint::new(is_heap_number, BranchHint::True),
                            &raw mut state,
                        ) {
                            Var::assign::<
                                _,
                                WasmInJSInliningReducer,
                                List1,
                                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                >,
                                AssemblerWasmInJSInliningReducer,
                                ConstantOp,
                                WasmInJSInliningReducer,
                            >(
                                result as *mut Var<Float32, AssemblerWasmInJSInliningReducer>,
                                ConstOrV::<Float32, f32>::from_v(
                                    AssemblerOpInterfaceWasmInJSInliningReducer::truncate_float64_to_float32(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                        )),
                                        ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                            AssemblerWasmInJSInliningReducer,
                                            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                            WasmInJSInliningReducer,
                                            ReducerBase<
                                                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                            >,
                                        >(
                                            this, V::cast(value)
                                        )),
                                    ),
                                ),
                            );
                            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                &raw mut state,
                            );
                        }
                        if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            &raw mut state,
                        ) {
                            Var::assign::<
                                _,
                                WasmInJSInliningReducer,
                                List1,
                                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                >,
                                AssemblerWasmInJSInliningReducer,
                                ConstantOp,
                                WasmInJSInliningReducer,
                            >(
                                result as *mut Var<Float32, AssemblerWasmInJSInliningReducer>,
                                ConstOrV::<Float32, f32>::from_v(
                                    AssemblerOpInterfaceWasmInJSInliningReducer::truncate_float64_to_float32(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                        )),
                                        ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<
                                            WasmTaggedToFloat64Descriptor,
                                            Object,
                                            Context,
                                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                            WasmInJSInliningReducer,
                                        >(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                OperatorProperty::NoProperties,
                                            ),
                                            value,
                                            context,
                                        )),
                                    ),
                                ),
                            );
                            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                &raw mut state,
                            );
                        }
                        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                }
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<WasmInJSInliningReducer>(result as *const Var<Float32, AssemblerWasmInJSInliningReducer>)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float64(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Float64> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(ScopedVar<Float64, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Float64, AssemblerWasmInJSInliningReducer>::construct_const_or_v::<f64, WasmInJSInliningReducer, (), (), (), (), ()>(this, ConstOrV::<Float64, f64>::from_v(V::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        value,
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                    result as *mut Var<Float64, AssemblerWasmInJSInliningReducer>,
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::untag_smi::<
                                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                >,
                                AssemblerWasmInJSInliningReducer,
                                TaggedBitcastOp,
                                AssemblerWasmInJSInliningReducer,
                                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                WasmInJSInliningReducer,
                                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                            >(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                V::cast(value),
                            )),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            ) {
                // A a shared wasm object could flow here, but we don't need to mark it as
                // shared for TSAN purposes, because we already did so when it flowed into
                // JS.
                let map = Self::load_map::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                >(this, value);
                // TODO(thibaudm): Handle map packing.
                let is_heap_number = AssemblerOpInterfaceWasmInJSInliningReducer::is_heap_number_map_2(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    V::from_v(map),
                );
                if caller_frame_state.base.base.valid() {
                    // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                    // are not Smi or HeapNumber to avoid calling conversion builtins
                    // that may throw (crbug.com/498709150).
                    AssemblerOpInterfaceWasmInJSInliningReducer::deoptimize_if_not_deoptimize_reason::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        DeoptimizeIfOp,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        WasmInJSInliningReducer,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        is_heap_number,
                        caller_frame_state.value(),
                        DeoptimizeReason::NotANumber,
                        &FeedbackSource::new(),
                    );
                    Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                        result as *mut Var<Float64, AssemblerWasmInJSInliningReducer>,
                        ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            AssemblerWasmInJSInliningReducer,
                            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                            WasmInJSInliningReducer,
                            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        >(this, V::cast(value))),
                    );
                } else {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
                        if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConditionWithHint::new(is_heap_number, BranchHint::True),
                            &raw mut state,
                        ) {
                            Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                                result as *mut Var<Float64, AssemblerWasmInJSInliningReducer>,
                                ConstOrV::<Float64, f64>::from_v(Self::heap_number_to_float64::<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    AssemblerWasmInJSInliningReducer,
                                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                    WasmInJSInliningReducer,
                                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                                >(
                                    this, V::cast(value)
                                )),
                            );
                            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                &raw mut state,
                            );
                        }
                        if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            &raw mut state,
                        ) {
                            Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                                result as *mut Var<Float64, AssemblerWasmInJSInliningReducer>,
                                ConstOrV::<Float64, f64>::from_op_index(Self::call_builtin::<
                                    WasmTaggedToFloat64Descriptor,
                                    Object,
                                    Context,
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    WasmInJSInliningReducer,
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
                            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                &raw mut state,
                            );
                        }
                        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                }
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<WasmInJSInliningReducer>(result as *const Var<Float64, AssemblerWasmInJSInliningReducer>)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_int32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Word32> {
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
            return AssemblerOpInterfaceWasmInJSInliningReducer::truncate_js_primitive_to_word32_or_deopt::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                V::cast(value),
                caller_frame_state.value(),
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                FeedbackSource::new(),
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::object!(ScopedVar<Word32, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Word32, AssemblerWasmInJSInliningReducer>::construct_const_or_v::<WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>, u32, WasmInJSInliningReducer, List1>(this, ConstOrV::<Word32, u32>::from_v(V::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        value,
                    ),
                    BranchHint::True,
                ),
                &raw mut state,
            ) {
                Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                    result as *mut Var<Word32, AssemblerWasmInJSInliningReducer>,
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::untag_smi::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        TaggedBitcastOp,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        WasmInJSInliningReducer,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        V::cast(value),
                    )),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            ) {
                Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                    result as *mut Var<Word32, AssemblerWasmInJSInliningReducer>,
                    ConstOrV::<Word32, u32>::from_op_index(Self::call_builtin::<
                        WasmTaggedNonSmiToInt32Descriptor,
                        Object,
                        Context,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
                    >(
                        this,
                        builtin::WasmTaggedNonSmiToInt32,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        value,
                        context,
                    )),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<WasmInJSInliningReducer>(result as *const Var<Word32, AssemblerWasmInJSInliningReducer>)
    }

    #[inline]
    pub unsafe fn from_js(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_int32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(Self::build_change_bigint_to_int64::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        WasmInJSInliningReducer,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    >(
                        this, input, context, caller_frame_state
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float64(this, input, context, caller_frame_state).base,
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
        // DCHECK_IMPLIES(caller_frame_state.valid(), type == wasm::WASM_EXTERN_REF);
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
            *(&raw mut t as *mut OpIndex).add(1) =
                AssemblerOpInterfaceWasmInJSInliningReducer::smi_constant_graph_visitor(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    Smi::from_int(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t);
            return OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmInJSInliningReducer::wasm_call_runtime::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                FunctionId::WasmJSToWasmObject,
                inputs,
                context,
                CanThrow::new(true),
            ));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            type_error = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_smi = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            process_heap_number = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            unwrap_custom_map = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            check_sharedness = Label::<LabelBase<false, HeapObject>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        input,
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                if want_extern {
                    AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                        _,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        done,
                        &TupleV::from_value(input),
                    );
                } else if want_any || want_eq || want_i31 {
                    AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                        _,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        done,
                        &TupleV::from_value(input),
                    );
                } else {
                    AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        type_error,
                        rt::zeroed!(tuple_0),
                    );
                }
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            );
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal_wasm_in_js_inlining_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        V::from_v(input),
                        V::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<
                            { RootIndex::NullValue as u16 },
                            Null,
                        >(rt::base_after::<AssemblerData, _, _>(
                            WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ),
                        ))),
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleV::<V<Object>>::from_value(if type_.base.use_wasm_null() {
                    V::<Object>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root_by_pointer_wasm_null(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                    ))
                } else {
                    input
                }),
            );
        } else if want_any || want_extern {
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal_wasm_in_js_inlining_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        V::<MaybeObject>::from_v(input),
                        V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root_by_pointer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                        )),
                    ),
                    BranchHint::False,
                ),
                type_error,
                rt::zeroed!(tuple_0),
            );
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                type_error,
                rt::zeroed!(tuple_0),
            );
        } else if want_extern {
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                check_sharedness,
                &TupleV::from_value(V::<HeapObject>::cast(input)),
            );
        } else if type_.base.has_index() {
            Self::build_check_indexed_struct_or_array::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(this, input, type_, done, type_error);
        } else {
            let map = Self::load_map::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(this, input);
            let instance_type = AssemblerOpInterfaceWasmInJSInliningReducer::load_instance_type_field_graph_visitor(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                map,
            );
            if want_string {
                let is_str = AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(is_str, BranchHint::True),
                    done,
                    &TupleV::from_value(input),
                );
            }
            if want_struct || want_eq {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal_value_numbering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::new(instance_types::WASM_STRUCT_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    check_sharedness,
                    &TupleV::from_value(V::<HeapObject>::cast(input)),
                );
            }
            if want_array || want_eq {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal_value_numbering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::new(instance_types::WASM_ARRAY_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    check_sharedness,
                    &TupleV::from_value(V::<HeapObject>::cast(input)),
                );
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal_value_numbering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::new(instance_types::HEAP_NUMBER_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    process_heap_number,
                    rt::zeroed!(tuple_0),
                );
            }
            if V8_FLAGS.wasm_merged_descriptors.to_value() && (want_any || want_eq || want_struct) {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal_value_numbering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    unwrap_custom_map,
                    rt::zeroed!(tuple_0),
                );
            }
            if want_any {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    check_sharedness,
                    &TupleV::from_value(V::<HeapObject>::cast(input)),
                );
            } else {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    type_error,
                    rt::zeroed!(tuple_0),
                );
            }
        }
        let is_bound_698 = AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            process_heap_number,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_698 {
            Self::canonicalize_heap_number(this, V::cast(input), done);
            if want_any {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    TupleV<V<HeapObject>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    check_sharedness,
                    &TupleV::from_value(V::<HeapObject>::cast(input)),
                );
            } else {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    type_error,
                    rt::zeroed!(tuple_0),
                );
            }
        }
        let is_bound_707 = AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            unwrap_custom_map,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_707 {
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                TupleV<V<HeapObject>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                check_sharedness,
                &TupleV::<V<HeapObject>>::from_value_2::<_, WasmCustomMap>(Self::unwrap_custom_map(this, input)),
            );
        }
        let (is_bound_711, heap_obj) = AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<HeapObject>>,
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            check_sharedness,
            SourceLocation::current_if_debug(),
        )
        .parts();
        if is_bound_711 {
            if want_any || want_extern {
                if V8_FLAGS.wasm_shared.to_value() && *SharedFlag::to_ref(&type_.base.is_shared()) {
                    Self::ensure_object_sharedness(this, heap_obj, done, runtime);
                } else {
                    AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                        _,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        List1,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        done,
                        &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj),
                    );
                }
            } else {
                Self::check_wasm_object_sharedness::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                >(this, heap_obj, type_, type_error);
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    done,
                    &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(heap_obj),
                );
            }
        }
        let is_bound_724 = AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *(&raw mut t_2 as *mut OpIndex) = input.base;
            *(&raw mut t_2 as *mut OpIndex).add(1) =
                AssemblerOpInterfaceWasmInJSInliningReducer::smi_constant_graph_visitor(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    Smi::from_int(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex>::of(&raw mut t_2);
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::wasm_call_runtime_by_pointer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        FunctionId::WasmJSToWasmObject,
                        inputs,
                        context,
                        CanThrow::new(true),
                    ),
                ),
            );
        }
        let is_bound_733 = AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            type_error,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_733 {
            AssemblerOpInterfaceWasmInJSInliningReducer::wasm_call_runtime::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer,
                UnreachableOp,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )));
        }
        let result =
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBoolV<V<Object>>, List1>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        OptionalOpIndex::from_op_index(result.base)
    }

    pub unsafe fn build_to_js_function_ref(this: *mut Self, ret_: V<WasmFuncRef>, context: V<Context>) -> V<Object> {
        let internal = WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::load_internal_function_from_func_ref::<
            List1,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            WasmInJSInliningReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            AssemblerWasmInJSInliningReducer,
            ConstantOp,
        >(
            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ret_,
            LoadOpKind::tagged_base().immutable(),
        );
        let maybe_external = V::<Object>::from_op_index(AssemblerOpInterfaceWasmInJSInliningReducer::load(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            internal.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmInternalFunction, external) as i32,
        ));
        rt::object!(ScopedVar<Object, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Object, AssemblerWasmInJSInliningReducer>::construct_v::<WasmInJSInliningReducer>(this, V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal_wasm_in_js_inlining_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        V::<MaybeObject>::from_v(maybe_external),
                        V::<MaybeObject>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::load_root_by_pointer_undefined_value(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                            ),
                        ),
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                    result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                    V::<Object>::from_op_index(Self::call_builtin::<
                        WasmInternalFunctionCreateExternalDescriptor,
                        WasmInternalFunction,
                        Context,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
                    >(
                        this,
                        builtin::WasmInternalFunctionCreateExternal,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        internal,
                        context,
                    )),
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            ) {
                Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                    result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                    maybe_external,
                );
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                &raw mut state,
            );
        }
        Var::to_v::<WasmInJSInliningReducer>(result as *const Var<Object, AssemblerWasmInJSInliningReducer>)
    }

    pub unsafe fn to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return V::from_v(Self::build_change_int32_to_number::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
                        WasmInJSInliningReducer,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    >(this, V::from_op_index(ret_)));
                }
                numeric_kind::I64 => {
                    return V::from_v(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_change_int64_to_bigint::<
                            List1,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            WasmInJSInliningReducer,
                        >(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            V::from_op_index(ret_),
                            StubCallMode::CallBuiltinPointer,
                        ),
                    );
                }
                numeric_kind::F32 => {
                    return V::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat32ToNumberDescriptor,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
                    >(
                        this,
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return V::from_op_index(Self::call_builtin_op_index::<
                        WasmFloat64ToTaggedDescriptor,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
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
                rt::object!(ScopedVar<Object, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Object, AssemblerWasmInJSInliningReducer>::construct_v::<WasmInJSInliningReducer>(this, V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmInJSInliningReducer);
                    if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal_wasm_in_js_inlining_reducer(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                )),
                                V::<MaybeObject>::from_op_index(ret_),
                                V::<MaybeObject>::from_v(
                                    AssemblerOpInterfaceWasmInJSInliningReducer::load_root_by_pointer_wasm_null(
                                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                        )),
                                    ),
                                ),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) {
                        Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                            result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                            V::<Object>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<
                                { RootIndex::NullValue as u16 },
                                Null,
                            >(rt::base_after::<AssemblerData, _, _>(
                                WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                ),
                            ))),
                        );
                        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    if AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        &raw mut state,
                    ) {
                        Var::assign::<_, WasmInJSInliningReducer, List1, (), (), (), (), ()>(
                            result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                            Self::build_to_js_function_ref(this, V::cast_op_index(ret_), context),
                        );
                        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        &raw mut state,
                    );
                }
                return Var::to_v::<WasmInJSInliningReducer>(
                    result as *const Var<Object, AssemblerWasmInJSInliningReducer>,
                );
            } else {
                // Non-nullable funcref.
                return Self::build_to_js_function_ref(this, V::cast_op_index(ret_), context);
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<
                { RootIndex::NullValue as u16 },
                Null,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))));
        }
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            runtime = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmInJSInliningReducer,
                GraphVisitor<WasmInJSInliningReducer>,
            >(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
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
            || (*SharedFlag::to_ref(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(get_type_canonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            goto_if!(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                        )),
                        V::from_op_index(ret_)
                    ),
                    BranchHint::None
                ),
                done,
                ret_,
                OpIndex
            );
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            goto_if!(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal_wasm_in_js_inlining_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                        )),
                        V::from_op_index(ret_),
                        V::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<
                            { RootIndex::WasmNull as u16 },
                            WasmNull,
                        >(rt::base_after::<AssemblerData, _, _>(
                            WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                            )
                        )))
                    ),
                    BranchHint::None
                ),
                done,
                AssemblerOpInterfaceWasmInJSInliningReducer::load_root_by_pointer(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                    ))
                ),
                Null
            );
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterfaceWasmInJSInliningReducer::load_instance_type_field_graph_visitor(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            AssemblerOpInterfaceWasmInJSInliningReducer::load_map_field::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer,
                LoadExternalPointerOp,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                V::from_op_index(ret_),
                SharedFlag::new(false),
            ),
        );
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    instance_types::FIRST_NONSTRING_TYPE as i32,
                )),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(is_string, BranchHint::None),
                runtime,
                rt::zeroed!(tuple_0),
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if V8_FLAGS.wasm_merged_descriptors.to_value() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if_not::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal_value_numbering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            )),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_),
                );
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::from_op_index(AssemblerOpInterfaceWasmInJSInliningReducer::load(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ret_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal_wasm_in_js_inlining_reducer(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                V::from_v(maybe_wrapper),
                V::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::load_root::<
                    { RootIndex::NullValue as u16 },
                    Null,
                >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )))),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto_if::<
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                ConditionWithHint::new(no_wrapper, BranchHint::False),
                runtime,
                rt::zeroed!(tuple_0),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
                _,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                done,
                &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(ret_),
            );
        }
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, OpIndex>(
                AssemblerOpInterfaceWasmInJSInliningReducer::wasm_call_runtime_by_pointer(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    FunctionId::WasmWasmToJSObject,
                    initializer_list::of(&[ret_]),
                    AssemblerOpInterfaceWasmInJSInliningReducer::no_context_constant_wasm_in_js_inlining_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                    ),
                    CanThrow::new(true),
                ),
            ),
        );
        let result =
            AssemblerOpInterfaceWasmInJSInliningReducer::control_flow_helper_bind::<_, TupleBoolV<V<Object>>, List1>(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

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
        // DCHECK_NOT_NULL(__ data()->isolate());
        // All parameters are set if and only if we are inlining the wrapper.
        // DCHECK_EQ(is_inlining_into_js, !inlined_internal_function.is_null());
        // DCHECK_EQ(is_inlining_into_js, js_context.valid());
        // DCHECK_EQ(is_inlining_into_js, lazy_frame_state.valid());
        // DCHECK_IMPLIES(!is_inlining_into_js, arguments.empty());
        // DCHECK_IMPLIES(!is_inlining_into_js, !lazy_deopt_on_throw);
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count = Signature::parameter_count((*this).sig as *const Signature<CanonicalValueType>) as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerWasmInJSInliningReducer::bind(
            WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
            AssemblerWasmInJSInliningReducer::new_block(WasmGraphBuilderBase::asm(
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
                *SmallVector::index_mut(params, i as usize) = *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(
                AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                    RegisterRepresentation::tagged(),
                    ptr::null(),
                ),
            );
            js_context = V::<Context>::from_op_index(
                AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                    RegisterRepresentation::tagged(),
                    ptr::null(),
                ),
            );
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *SmallVector::index_mut(params, i as usize) =
                    AssemblerOpInterfaceWasmInJSInliningReducer::parameter_register_representation::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        )),
                        i + param_offset,
                        RegisterRepresentation::tagged(),
                        ptr::null(),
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
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterfaceWasmInJSInliningReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer,
                UnreachableOp,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
            // DCHECK(js_closure.valid());
            let sfi = Self::load_shared_function_info::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                WasmInJSInliningReducer,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            >(this, V::from_v(js_closure));
            let function_data =
                V::<WasmFunctionData>::cast(AssemblerOpInterfaceWasmInJSInliningReducer::load_trusted_pointer::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    LoadTrustedPointerOp,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    ConstantOp,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    V::from_v(sfi),
                    LoadOpKind::tagged_base().immutable(),
                    CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                ));
            internal = OptionalV::from_v(V::<WasmInternalFunction>::cast(
                AssemblerOpInterfaceWasmInJSInliningReducer::load_protected_pointer_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    V::from_v(function_data),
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
            let arg = Self::from_js(
                this,
                V::from_op_index(*SmallVector::index_mut(params, i as usize)),
                js_context,
                Signature::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize),
                caller_frame_state,
            );
            if !arg.has_value() {
                // DCHECK(__ generating_unreachable_operations());
                return V::from_op_index(OpIndex::invalid());
            }
            *SmallVector::index_mut(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let mut inlining_result = WasmBodyInliningResult::new();
        if __optional_storage_base::has_value_2(&raw const (*this).inlined_function_data.base.base.base.base.base) {
            check_3!(V8_FLAGS.wasm_in_js_inlining_body, c"v8_flags.wasm_in_js_inlining_body");
            *SmallVector::index_mut(args, 0) = AssemblerOpInterfaceWasmInJSInliningReducer::wasm_instance_data::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
            >(rt::base_after::<AssemblerData, _, _>(
                WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>),
            ))
            .base;
            inlining_result = WasmInJSInliningReducer::try_inline_wasm_body(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                optional::value_mut_2(&raw mut (*this).inlined_function_data),
                vector_of::<_, OpIndex>(args).to_vector(),
                lazy_deopt_on_throw,
            );
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if AssemblerWasmInJSInliningReducer::generating_unreachable_operations(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )) {
                // DCHECK(inlining_result.success);
                return V::from_op_index(OpIndex::invalid());
            } else if inlining_result.result.base.base.valid() {
                // DCHECK(inlining_result.success);
                // DCHECK_EQ(returns.size(), 1);
                *SmallVector::index_mut(returns, 0) = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            // DCHECK_EQ(is_inlining_into_js, !internal.has_value());
            let pair { first: target, second: implicit_arg } = if (*this).is_inlining_into_js {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg_direct_handle::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, WasmInJSInliningReducer>(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, DirectHandle::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg::<
                    List1,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    WasmInJSInliningReducer,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                >(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, internal.value())
            };
            *SmallVector::index_mut(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                )),
                (*this).sig,
                target,
                vector_of(args),
                vector_of(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v(Self::convert_wasm_results_to_js::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            WasmInJSInliningReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
        >(this, vector_of(returns), js_context))
    }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait WordPtrEqual: Sized {
    unsafe fn word_ptr_equal(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word64, usize>,
    ) -> V<Word32>;
}

pub trait ObjectIsBigint: Sized {
    unsafe fn object_is_bigint(this: *mut Self, object: V<Object>) -> V<Word32>;
}

rt::forward!(WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> as ToJs: to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> = Self::to_js);
rt::forward!(WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> as ToJs: to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> = Self::to_js);

pub trait ToJs: Sized {
    unsafe fn to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object>;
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
        let type_ = Signature::get_param((*(*this).this_).sig as *const Signature<CanonicalValueType>, index);
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.base.machine_type())
        };
        *(*(*this).args).index(index.wrapping_add(1)) =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
        let type_ = Signature::get_return((*(*this).this_).sig as *const Signature<CanonicalValueType>, index);
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.base.machine_type())
        };
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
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
    TSCallDescriptor::create(call_desc, CanThrow::new(false), LazyDeoptOnThrow::new(false), zone, ptr::null())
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
