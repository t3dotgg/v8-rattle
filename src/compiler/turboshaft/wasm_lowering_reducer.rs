// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-lowering-reducer.h

use crate::instance_types;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{OptionalObject, eq_x_v, optional};
use crate::lib::tuple::{
    TupleBoolObjectWord32, TupleBoolObjectWord64, TupleBoolV, TupleConstOrV, TupleObjectWord32ConstOrV,
    TupleObjectWord32V, TupleObjectWord64ConstOrV, TupleObjectWord64V, TupleV, tuple_0,
};
use crate::lib::utility::pair;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strong_alias::{CanThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::{List1MachineLoweringReducer, List1ReducerBase};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint, OBJECT_ALIGNMENT, TAGGED_SIZE};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{TrapId, trap_id};
use crate::src::compiler::globals::{MINUS_ZERO_BITS, MemoryAccessKind};
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    Bind, BitcastTaggedToWordPtr, BranchAndBind, ConditionWithHint,
    ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, CurrentBlock, Data, EmitProjectionReducer,
    GeneratingUnreachableOperations, Goto, GraphEmitter, InputGraph, Label, LabelBase, LabelBaseBlockDataObject,
    LabelBaseLikelyness, LabelBaseObject, LabelBase_2, Load, LoadExternalPointer, LoadInstanceTypeField, LoadMapField,
    LoopLabelObject, NewBlock, PhiOpIndex, ReduceIfReachableChange, ReduceIfReachableComparison,
    ReduceIfReachableTrapIf, ReduceIfReachableWordBinop, ReduceIsNull, ReduceNull, ReduceRootConstant, ReducerBase,
    Resolve, StackBottom, Word32Constant,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{WasmRefFunc, WasmRefFuncArguments};
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor, ReduceAnyConvertExtern, ReduceArrayAtomicRmw, ReduceArrayGet, ReduceArrayLength, ReduceArraySet,
    ReduceAssertNotNull, ReduceExternConvertAny, ReduceGlobalGet, ReduceGlobalSet, ReduceIsRootConstant,
    ReduceRttCanon, ReduceStringAsWtf16, ReduceStringPrepareForGetCodeUnit, ReduceStructAtomicRmw, ReduceStructGet,
    ReduceStructSet, ReduceWasmAllocateArray, ReduceWasmAllocateStruct, ReduceWasmRefFunc, ReduceWasmTypeAnnotation,
    ReduceWasmTypeCast, ReduceWasmTypeCheck,
};
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if_4;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::IntPtrConstant;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, EagerFrameState, Float64, None_, OpIndex, OptionalOpIndex, OptionalV, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ArraySetOpKind, AtomicRMWOpBinOp, BranchOp, ConstantOpStorage, LoadOpKind, Operation, OperationT, StructGetOp,
    StructSetOpKind, WasmTypeCheckOp,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::runtime_call_descriptors::WasmExternConvertAnyArguments;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceConstantContinuation, ReduceLoadContinuation, ReduceOperationWith11Args, ReduceOperationWith2Args,
    ReduceOperationWith7Args, ReduceStoreContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::{
    CHAR_WIDTH_BAILOUT_SENTINEL, CheckForNull, NullCheckStrategy, SubtypeCheckExactness, WasmTypeCheckConfig,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedUInt32Array, PrimitiveArrayBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    IS_INDIRECT_STRING_MASK, STRING_ENCODING_MASK, STRING_REPRESENTATION_MASK, UNCACHED_EXTERNAL_STRING_MASK,
    kConsStringTag, kExternalStringTag, kSeqStringTag, kThinStringTag,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{MaybeObject, Union, Union3};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    ModuleTypeIndex, ValueKind, ValueType, WASM_ANY_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_I32, WASM_REF_I31,
    WASM_STRING_REF, generic_kind, is_null_kind,
};
use crate::src::wasm::wasm_constants::{
    INT31_MAX_VALUE, INT31_MIN_VALUE, MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmGlobal, WasmModule, get_subtyping_depth};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmNull, WasmStruct, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::{is_heap_subtype_of, is_subtype_of_value_type};
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::ReduceIfReachableShift;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoweringReducer<Next> {
    pub base: Next,
    pub module: *const WasmModule,
    /// Wasm-in-JS inlining runs in the JS pipeline where we cannot use the
    /// trap handler. For these cases, `is_wasm()` ensures we use explicit checks.
    pub null_check_strategy: NullCheckStrategy,
}

impl<Next: Copy> WasmLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        Next: Construct<U, V, (), (), (), (), (), (), (), ()>,
        T: Data,
        Self: Asm<T>,
    {
        <Next as Construct<U, V, (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
        (*this).module = PipelineData::wasm_module(<T as Data>::data(<Self as Asm<T>>::asm(this)));
        (*this).null_check_strategy =
            if is_trap_handler_enabled() && PipelineData::is_wasm(<T as Data>::data(<Self as Asm<T>>::asm(this))) {
                NullCheckStrategy::TrapHandler
            } else {
                NullCheckStrategy::Explicit
            };
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    /// Converts the index of an array access for the address computation.
    /// The index is less than the array length, which is less than 2^30 (see
    /// {WasmArray::max_length}): the access passed its bounds check, or the
    /// check was removed because it was shown to succeed. So the zero and
    /// sign extensions of the index are equal (except with the test-only
    /// --wasm-skip-bounds-checks). We use the zero extension, as for memory32
    /// accesses: on x64 and arm64, 32-bit operations clear the upper half of
    /// registers, so it is usually free. On riscv64, loong64 and mips64, which
    /// keep 32-bit values sign-extended, it can cost an instruction.
    #[inline]
    pub unsafe fn array_index_to_int_ptr<T: Copy, U: Copy>(this: *mut Self, index: V<Word32>) -> V<Word64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>> + Resolve<Word32, u32>,
        Self: Asm<T>,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_uint32_to_uint_ptr(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            index,
        )
    }

    #[inline]
    pub unsafe fn representation_for(this: *mut Self, type_: ValueType, is_signed: bool) -> MemoryRepresentation {
        match type_.base.kind() {
            ValueKind::I8 => {
                if is_signed {
                    MemoryRepresentation::int8()
                } else {
                    MemoryRepresentation::uint8()
                }
            }
            ValueKind::I16 => {
                if is_signed {
                    MemoryRepresentation::int16()
                } else {
                    MemoryRepresentation::uint16()
                }
            }
            ValueKind::I32 => {
                if is_signed {
                    MemoryRepresentation::int32()
                } else {
                    MemoryRepresentation::uint32()
                }
            }
            ValueKind::I64 => {
                if is_signed {
                    MemoryRepresentation::int64()
                } else {
                    MemoryRepresentation::uint64()
                }
            }
            ValueKind::F16 => MemoryRepresentation::float16(),
            ValueKind::F32 => MemoryRepresentation::float32(),
            ValueKind::F64 => MemoryRepresentation::float64(),
            ValueKind::S128 => MemoryRepresentation::simd128(),
            ValueKind::Ref | ValueKind::RefNull => MemoryRepresentation::any_tagged(),
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn object_is_unshared<T: Copy, U: Copy>(this: *mut Self, object: V<HeapObject>) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
        Self: Asm<T>,
    {
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_page_flags::<
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), object);
        let is_shared = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word64, usize>::from_v(flags),
            ConstOrV::<Word64, usize>::new(MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_equal(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word64, usize>::from_v(is_shared),
            ConstOrV::<Word64, usize>::new(0),
        )
    }

    #[inline]
    pub unsafe fn reject_shared_wasm_objects_if_unshared<T: Copy, U: Copy>(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        result_label: *mut Label<LabelBase<false, Word32>>,
    ) where
        T: GeneratingUnreachableOperations + CurrentBlock + NewBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: BranchAndBind
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + Word32Constant
            + Resolve<Word32, u32>,
        Self: Asm<T>,
    {
        if !V8_FLAGS.wasm_shared.to_bool()
            || *SharedFlag::to_bool(&config.to.base.is_shared())
            || *SharedFlag::to_bool(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConditionWithHint::new(Self::object_is_unshared::<T, U>(this, object), BranchHint::True),
            result_label,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(<AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            > as Word32Constant>::word32_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                0,
            )),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_type_check_abstract<T: Copy, U: Copy>(
        this: *mut Self,
        object: V<Object>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32>
    where
        T: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        Self: Asm<T> + RejectNonWasmObject,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: IsNull
            + Word32Constant
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + BranchAndBind
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + LoadExternalPointer<(), (), (), (), (), ()>
            + ReduceIfReachableShift<Word, V<Word>>
            + Goto
            + LoadInstanceTypeField
            + LoadMapField
            + PhiOpIndex<(), (), ()>,
    {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base =
            SharedFlag::new(V8_FLAGS.wasm_shared.to_bool() && *SharedFlag::to_bool(&config.from.base.is_shared()));
        let mut result = V::<Word32>::new();
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                T,
                GraphVisitor<WasmLoweringReducer<Next>>,
            >(
                <Self as Asm<T>>::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    config.from,
                );
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let result_2: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            config.from,
                        ),
                        BranchHint::False,
                    ),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                    > as Word32Constant>::word32_constant(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        result_2,
                    )),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        object,
                    )
                } else {
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 0)
                };
                break 'once;
            }
            if only_needs_not_smi_check {
                result = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        )),
                        ConstOrV::<Word32, u32>::new(0),
                    )
                } else {
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 1)
                };
                break 'once;
            }
            if object_can_be_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        ),
                        BranchHint::False,
                    ),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(if config.to.base.can_be_i31() { 1 } else { 0 }),
                );
            }
            if to_kind == generic_kind::EQ {
                Self::reject_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                // TODO(jkummerow): Here and elsewhere in this file, use
                // {LoadImmutableMapField} whenever the input is guaranteed to be a
                // Wasm object (i.e. not a string).
                <Self as RejectNonWasmObject>::reject_non_wasm_object(
                    this,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object)),
                        SharedFlag::new(false),
                    ),
                    end_label,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::reject_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    instance_types::WASM_ARRAY_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::reject_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    end_label,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        BranchHint::True,
                    ),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                // Only the first access to an object needs to set the right
                // right {shared_base} as long as that's only used for TSan, but let's
                // be consistent and future-proof.
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    shared_base,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            shared_base,
                        ),
                    );
                result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            (),
            (),
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            end_label,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(result),
        );
        let final_result =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                U,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                end_label,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        final_result
    }

    #[inline]
    pub unsafe fn trap_on_shared_wasm_objects_if_unshared<T: Copy, U: Copy>(
        this: *mut Self,
        object: V<HeapObject>,
        config: WasmTypeCheckConfig,
        frame_state: OptionalV<EagerFrameState>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableTrapIf
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
        Self: Asm<T>,
    {
        if !V8_FLAGS.wasm_shared.to_bool()
            || *SharedFlag::to_bool(&config.to.base.is_shared())
            || *SharedFlag::to_bool(&config.from.base.is_shared())
            || !config.from.base.is_reference_to(generic_kind::ANY)
        {
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(Self::object_is_unshared::<T, U>(this, object)),
            frame_state,
            trap_id::TRAP_ILLEGAL_CAST,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_type_cast_abstract<T: Copy, U: Copy>(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object>
    where
        T: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        Self: Asm<T> + TrapOnNonWasmObject,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableTrapIf
            + Resolve<Word32, u32>
            + IsNull
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Word32Constant
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + Load
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + LoadExternalPointer<(), (), (), (), (), ()>
            + ReduceIfReachableShift<Word, V<Word>>
            + LoadInstanceTypeField
            + LoadMapField
            + Goto
            + BranchAndBind,
    {
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        // anyref may contain shared objects. However, since we reject shared
        // objects before accessing object fields in that case, we can just pass
        // `config.from.is_shared()` as `shared_base`.
        let shared_base =
            SharedFlag::new(V8_FLAGS.wasm_shared.to_bool() && *SharedFlag::to_bool(&config.from.base.is_shared()));
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = Label::<LabelBase_2<false>>::construct_assembler::<T, GraphVisitor<WasmLoweringReducer<Next>>>(
                <Self as Asm<T>>::asm(this),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            config.from,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            let only_needs_not_smi_check = !config.to.base.can_be_i31()
                && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module);
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need.
            if config.from.base.is_nullable()
                && !WASM_REF_I31.base.eq(config.to)
                && !(only_needs_not_smi_check && config.to.base.is_nullable())
            {
                let is_null = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IsNull>::is_null(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    object,
                    config.from,
                );
                if config.to.base.is_nullable() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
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
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConditionWithHint::new(is_null, BranchHint::False),
                        end_label,
                        rt::zeroed!(tuple_0),
                    );
                } else if !V8_FLAGS.wasm_skip_null_checks.to_bool() {
                    // TODO(jkummerow): Consider using a trapping map load instead, and
                    // adjusting its message to be "illegal cast" instead of "null deref".
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(is_null),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: V<Word32> = if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        object,
                    )
                } else {
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 0)
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(success),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            if only_needs_not_smi_check {
                if object_can_be_i31 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        )),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
                break 'once;
            }
            if object_can_be_i31 {
                if config.to.base.can_be_i31() {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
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
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::is_smi(
                                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                                object,
                            ),
                            BranchHint::False,
                        ),
                        end_label,
                        rt::zeroed!(tuple_0),
                    );
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::is_smi(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                        )),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            }
            if to_kind == generic_kind::EQ {
                Self::trap_on_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                <Self as TrapOnNonWasmObject>::trap_on_non_wasm_object(
                    this,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object)),
                        shared_base,
                    ),
                    frame_state,
                );
                break 'once;
            }
            if to_kind == generic_kind::ARRAY {
                Self::trap_on_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                // Same as above.
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_ARRAY_TYPE,
                            shared_base,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                Self::trap_on_shared_wasm_objects_if_unshared::<T, U>(
                    this,
                    V::<HeapObject>::cast::<Object>(object),
                    config,
                    frame_state,
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    fallthrough =
                        Label::<LabelBase_2<false>>::construct_assembler::<T, GraphVisitor<WasmLoweringReducer<Next>>>(
                            <Self as Asm<T>>::asm(this),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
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
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_STRUCT_TYPE,
                            shared_base,
                        ),
                        BranchHint::True,
                    ),
                    fallthrough,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::has_instance_type(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            instance_types::WASM_CUSTOM_MAP_TYPE,
                            shared_base,
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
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
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    fallthrough,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    fallthrough,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                // TODO(manoskouk): Refine `shared_base` if needed.
                let instance_type =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            object,
                            shared_base,
                        ),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                        ),
                    ),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                break 'once;
            }
            unreachable!();
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), end_label, rt::zeroed!(tuple_0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            end_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        object
    }

    #[inline]
    pub unsafe fn load_immediate_super_rtt<T: Copy, U: Copy>(this: *mut Self, map: V<Map>) -> V<Object>
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Load,
    {
        V::<Object>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            map.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(Map, dependent_code) as i32,
        ))
    }

    #[inline]
    pub unsafe fn should_lower_into_branch<T: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        check: *const WasmTypeCheckOp,
    ) -> bool
    where
        Self: Asm<T>,
        T: InputGraph,
    {
        if !WasmTypeCheckOp::rtt(check).base.has_value() || !(*check).base.base.saturated_use_count.is(1) {
            return false;
        }
        // The type check and the branch must be in the same block: this is the
        // only case where the branch using the type check can be found cheaply (it
        // ends the block). This function is called twice: when visiting the type
        // check, to decide whether to skip it, and when visiting the branch, to
        // decide whether to lower the type check into it. Without this condition,
        // a type check in a previous block would be emitted twice: in value form
        // when visited (a dead copy, left for dead-code elimination to remove),
        // and again in the branch.
        let block = GraphVisitor::<WasmLoweringReducer<Next>>::current_input_block(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
        );
        if !Block::contains(block, ig_index) {
            return false;
        }
        let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(Block::last_operation(
            block,
            <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
        ));
        !branch.is_null() && BranchOp::condition(branch).base.eq(ig_index)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn lower_global_set_or_get<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        instance: index::V<WasmTrustedInstanceData>,
        value: index::V<Any>,
        global: *const WasmGlobal,
        mode: WasmLoweringReducerGlobalMode,
    ) -> OpIndex
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + Resolve<Word32, u32>
            + IntPtrConstant
            + Word32Constant
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Load,
        T: GeneratingUnreachableOperations + Data,
        EmitProjectionReducer<V>: ReduceOperationWith7Args<ReduceLoadContinuation<V>, W, X, Y, X, (), ()>
            + ReduceOperationWith11Args<ReduceStoreContinuation<V>, W, X, Y, X, (), ()>
            + ReduceOperationWith2Args<ConstantOpStorage, ReduceConstantContinuation<V>, X, W>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, X, W>,
    {
        let is_mutable = (*global).mutability;
        if is_mutable && (*global).imported {
            let buffers = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
            ));
            let offsets = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
            ));
            let buffer = index::V::<Union<ByteArray, FixedArray>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                buffers.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    (*global).mutable_imported_global_index as i32,
                ),
            ));
            let offset_from_tagged_buffer =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    index::V::<Word32>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                    >::load_optional_op_index::<EmitProjectionReducer<V>, V, W, X, Y, X>(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        offsets.base,
                        OptionalOpIndex::from_op_index(OpIndex::invalid()),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::uint32(),
                        FixedUInt32Array::offset_of_element_at((*global).mutable_imported_global_index as i32),
                        0,
                    )),
                );
            // Note: We need to use `{Load,Store}Op::Kind::tagged_base()` below for
            // correct typing, but that automatically subtracts `HEAP_OBJECT_TAG` so we
            // explicitly add it back as immediate offset.
            // This results in a more compact memory operand (no immediate).
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_optional_op_index::<
                    EmitProjectionReducer<V>,
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base),
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    HEAP_OBJECT_TAG,
                    0,
                );
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_optional_op_index::<
                    EmitProjectionReducer<V>,
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    OptionalOpIndex::from_op_index(offset_from_tagged_buffer.base),
                    value.base,
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    if (*global).type_.base.is_ref() {
                        WriteBarrierKind::FullWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                    HEAP_OBJECT_TAG,
                    0,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
            }
            OpIndex::invalid()
        } else if (*global).type_.base.is_ref() {
            let buffer = index::V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset =
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    load_kind,
                    MemoryRepresentation::any_tagged(),
                    offset,
                )
            } else {
                // TODO(jkummerow): Set {WriteBarrierKind::PointerWriteBarrier} when
                // we know that {value} cannot be a Smi.
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_i32::<
                    EmitProjectionReducer<V>,
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        } else {
            let buffer = index::V::<ByteArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            >::load(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
            ));
            let offset = <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*(*global).index_in_buffer() as i32);
            if matches!(mode, WasmLoweringReducerGlobalMode::Load) {
                let mut load_kind = LoadOpKind::tagged_base();
                if !is_mutable {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    load_kind,
                    Self::representation_for(this, (*global).type_, true),
                    offset,
                )
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_i32::<
                    EmitProjectionReducer<V>,
                    V,
                    W,
                    X,
                    Y,
                    X,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    buffer.base,
                    value.base,
                    LoadOpKind::tagged_base(),
                    Self::representation_for(this, (*global).type_, true),
                    WriteBarrierKind::NoWriteBarrier,
                    offset,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
        }
    }

    #[inline]
    pub unsafe fn null_checks_for_struct_op(
        this: *mut Self,
        null_check: CheckForNull,
        field_index: i32,
    ) -> pair<bool, bool> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && (matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        pair::with_u1(explicit_null_check, implicit_null_check)
    }
}

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> Construct<T, U, V, (), (), (), (), (), (), ()> for WasmLoweringReducer<Next>
where
    Next: Construct<U, V, (), (), (), (), (), (), (), ()>,
    T: Data,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmLoweringReducer::<Next>::construct::<T, U, V>(this) }
}

impl<Next: Copy> Destroy for WasmLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmLoweringReducer::<Next>::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmLoweringReducerGlobalMode {
    Load,
    Store,
}

/// An early exit of a type check: when its condition is true (or false, if
/// {negated}), the result of the type check is {result_value}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyExitConfig<Next> {
    pub negated: bool,
    pub result_value: bool,
    pub _of: std::marker::PhantomData<Next>,
}

impl
    WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmLoweringReducerMachineOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_global_get(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        global: *const WasmGlobal,
    ) -> V<Any> {
        V::<Any>::from_op_index(Self::lower_global_set_or_get::<
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            List1ReducerBase,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
        >(
            this,
            instance,
            V::<Any>::from_op_index(OpIndex::invalid()),
            global,
            WasmLoweringReducerGlobalMode::Load,
        ))
    }

    #[inline]
    pub unsafe fn reduce_global_set(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::lower_global_set_or_get::<
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            List1ReducerBase,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
        >(this, instance, value, global, WasmLoweringReducerGlobalMode::Store)
    }

    #[inline]
    pub unsafe fn reduce_root_constant(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_root_register::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                (),
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this))),
            LoadOpKind::raw_aligned().immutable(),
            MemoryRepresentation::any_uncompressed_tagged(),
            IsolateData::root_slot_offset(index),
        )
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(this: *mut Self, object: OpIndex, index: RootIndex) -> V<Word32> {
        if RootsTable::is_read_only(index) {
            let root = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::bitcast_word_ptr_to_tagged_object_word64::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::uint_ptr_constant::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), crate::static_roots::AddressOf(index) as usize)));
            return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<MaybeObject>::from_op_index(object),
                V::<MaybeObject>::from_v::<Object>(root),
            );
        }
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tagged_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<MaybeObject>::from_op_index(object),
            V::<MaybeObject>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::root_constant_with_index::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), index),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_null(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_root_constant(this, index)
    }

    #[inline]
    pub unsafe fn reduce_is_null(this: *mut Self, object: OpIndex, type_: ValueType) -> V<Word32> {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_is_root_constant(this, object, index)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if V8_FLAGS.wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || type_.base.can_be_i31()
                || is_subtype_of_value_type(
                    WASM_EXN_REF.as_non_null().base.to_value_type(),
                    type_.as_non_shared(),
                    (*this).module,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOpKind::trap_on_null();
                if *SharedFlag::to_bool(&type_.base.is_shared()) {
                    load_kind = load_kind.shared_base();
                }
                if !V8_FLAGS.wasm_stringref.to_bool()
                    || !is_subtype_of_value_type(
                        WASM_STRING_REF.as_non_null().base.to_value_type(),
                        type_.as_non_shared(),
                        (*this).module,
                    )
                {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object.base,
                    load_kind,
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                );
                return object;
            }
        }
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_eager_frame_state(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    type_,
                ),
            ),
            frame_state,
            trap_id,
        );
        object
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(this: *mut Self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> {
        let map_offset = FixedArray::offset_of_data_start_fixed_array()
            .wrapping_add((type_index.base.index as i32).wrapping_mul(TAGGED_SIZE));
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            rtts.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::any_tagged(),
            map_offset,
        ))
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_check_rtt(this, object, rtt, config)
        } else {
            Self::reduce_wasm_type_check_abstract::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(this, object, config)
        }
    }

    /// A type check whose only use is the branch ending its block (br_on_cast,
    /// br_on_cast_fail, or an `if` on a ref.test) is lowered directly into that
    /// branch, rather than into a Phi of the results of the different checks
    /// that the branch then tests: each comparison then ends up in the same block
    /// as the branch that uses it, which the InstructionSelector can combine.
    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        this: *mut Self,
        ig_index: V<Word32>,
        check: *const WasmTypeCheckOp,
    ) -> V<Word32> {
        if Self::should_lower_into_branch::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(
            this,
            ig_index.base,
            check,
        ) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph_wasm_type_check_op_index_2::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, ig_index.base, check))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let check =
            Operation::try_cast::<WasmTypeCheckOp, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(Graph::get(
                AssemblerWasmLoweringReducerMachineOptimizationReducer::input_graph(Self::asm(this)),
                BranchOp::condition(branch).base,
            ));
        if check.is_null()
            || !Self::should_lower_into_branch::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(
                this,
                BranchOp::condition(branch).base,
                check,
            )
        {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            >::reduce_input_graph_branch(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                ig_index.base,
                branch,
            ));
        }
        // The type check was skipped when visiting it.
        Self::branch_on_wasm_type_check_rtt(
            this,
            GraphVisitor::<
                WasmLoweringReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >,
            >::map_to_new_graph_v::<Object, false, AssemblerWasmLoweringReducerMachineOptimizationReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                WasmTypeCheckOp::object(check),
                -1,
            ),
            GraphVisitor::<
                WasmLoweringReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >,
            >::map_to_new_graph_v::<Map, false, AssemblerWasmLoweringReducerMachineOptimizationReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                WasmTypeCheckOp::rtt(check).value(),
                -1,
            ),
            (*check).config,
            GraphVisitor::<
                WasmLoweringReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >,
            >::map_to_new_graph(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const GraphVisitor<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                (*branch).if_true,
            ),
            GraphVisitor::<
                WasmLoweringReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >,
            >::map_to_new_graph(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const GraphVisitor<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                (*branch).if_false,
            ),
            (*branch).hint,
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_cast_rtt(this, object, rtt, frame_state, config)
        } else {
            Self::reduce_wasm_type_cast_abstract::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(this, object, frame_state, config)
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end_label = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            null_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            smi_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            int_to_smi_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            heap_number_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            custom_map_wrapper_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    GraphVisitor<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        WASM_EXTERN_REF.base.to_value_type(),
                    ),
                    BranchHint::None,
                ),
                null_label,
                rt::zeroed!(tuple_0),
            );
        }
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            smi_label,
            rt::zeroed!(tuple_0),
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::HEAP_NUMBER_TYPE,
                    SharedFlag::new(false),
                ),
                BranchHint::None,
            ),
            heap_number_label,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::new(false),
                ),
                BranchHint::None,
            ),
            custom_map_wrapper_label,
            rt::zeroed!(tuple_0),
        );
        // For anything else, just pass through the value.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        if is_nullable {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), null_label, SourceLocation::current_if_debug()
            )
            .parts();
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                (),
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                end_label,
                &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::null::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), WASM_ANY_REF.base.to_value_type()
                    ),
                ),
            );
        }
        // Canonicalize SMI.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), smi_label, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_number_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let float_value = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_heap_number_value(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapNumber>::cast::<Object>(object),
        );
        // Check range of float value.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64_2::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MIN_VALUE as f64
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64_2::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MAX_VALUE as f64
                        ),
                    ),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is -0.
        let float_bits = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::bitcast_float64_to_word64(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Float64, f64>::from_v(float_value),
        );
        let is_minus_zero = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word64_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(float_bits),
            ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(is_minus_zero, BranchHint::None),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::truncate_float64_to_int32_overflow_undefined_2::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(float_value));
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(int_value),
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            int_to_smi_label,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), int_to_smi_label, SourceLocation::current_if_debug()
        )
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<Smi>, Smi>(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            custom_map_wrapper_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let custom_map =
            V::<WasmCustomMap>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ));
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<WasmCustomMap>, WasmCustomMap>(custom_map),
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase<false, Object>,
                TupleBoolV<V<Object>>,
                List1ReducerBase,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, WASM_ANY_REF.base.to_value_type()), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            (),
                            (),
                            (),
                            List1ReducerBase,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            end,
                            &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::null::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    WASM_EXTERN_REF.base.to_value_type(),
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        let maybe_shared = SharedFlag::new(V8_FLAGS.wasm_shared.to_bool());
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    maybe_shared,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper =
            V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    maybe_wrapper,
                    WASM_EXTERN_REF.base.to_value_type(),
                ),
                BranchHint::False,
            ),
            end,
            &TupleV::<V<Object>>::from_u(maybe_wrapper),
        );
        let wrapper: V<JSObject> = if matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerMachineOptimizationReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::Wasm
        ) {
            V::<JSObject>::from_op_index(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::wasm_call_runtime::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerWasmLoweringReducerMachineOptimizationReducer::phase_zone(Self::asm(this)),
                    FunctionId::WasmExternConvertAny,
                    initializer_list::of(&[object.base]),
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::no_context_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ),
                    CanThrow::new(true),
                ),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::call_runtime_wasm_extern_convert_any::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
                &WasmExternConvertAnyArguments { object },
            )
        };
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end,
            &TupleV::<V<Object>>::from_u_2::<V<JSObject>, JSObject>(wrapper),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1ReducerBase,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation(this: *mut Self, value: V<Object>, type_: ValueType) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn reduce_struct_get(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional<u8>,
    ) -> V<Any> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_eager_frame_state(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if *SharedFlag::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
            load_kind = load_kind.shared_base();
        }
        if field_index == StructGetOp::DESC_FIELD_INDEX {
            // Can't use {LoadMapField} because that doesn't support specifying
            // {LoadOp::Kind::trap_on_null}.
            let map = V::<Map>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                load_kind.immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(HeapObject, map) as i32,
            ));
            if *SharedFlag::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                unimplemented!();
            }
            if V8_FLAGS.wasm_merged_descriptors.to_bool() {
                return V::from_v::<Map>(map);
            }
            return V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                map.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(Map, instance_descriptors) as i32,
            ));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), is_signed);
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object.base,
            load_kind,
            repr,
            WasmStruct::field_offset(type_, field_index),
        ))
    }

    #[inline]
    pub unsafe fn reduce_struct_set(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_eager_frame_state(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut store_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: NoWriteBarrier
        //  - if {value} is never an i31: PointerWriteBarrier
        // And apply the same logic to array_set.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::store_atomic_memory_order::<
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object.base,
            value.base,
            store_kind,
            repr,
            write_barrier,
            memory_order,
            WasmStruct::field_offset(type_, field_index),
            0,
            matches!(kind, StructSetOpKind::Initialize),
            TRUSTED_POINTER_NULL_TAG,
        );
        V::from_op_index(OpIndex::invalid())
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<Word> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), false);
        let offset =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                WasmStruct::field_offset(type_, field_index).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            );
        let kind: MemoryAccessKind =
            if implicit_null_check { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal };
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            V::<Word>::from_op_index(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::atomic_compare_exchange::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Any>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                    offset,
                    expected.value(),
                    value,
                    repr.to_register_representation(),
                    repr,
                    kind,
                    RegisterRepresentation::tagged(),
                ),
            )
        } else {
            V::<Word>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::atomic_rmw::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                kind,
                RegisterRepresentation::tagged(),
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_array_get(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: optional<u8>,
        shared_base: SharedFlag,
    ) -> V<Any> {
        let is_mutable = (*array_type).base.mutability();
        let mut load_kind = LoadOpKind::tagged_base();
        if !is_mutable {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            load_kind = load_kind.atomic();
        }
        if *SharedFlag::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_optional_op_index::<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                array.base,
                OptionalOpIndex::from_op_index(
                    Self::array_index_to_int_ptr::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        List1ReducerBase,
                    >(this, index)
                    .base,
                ),
                load_kind,
                Self::representation_for(this, (*array_type).element_type(), is_signed),
                WasmArray::header_size_with_is_shared((*array_type).base.is_shared()),
                (*array_type).element_type().base.value_kind_size_log2(),
            ),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_array_set(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::store_optional_op_index_atomic_memory_order::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array.base, OptionalOpIndex::from_op_index(Self::array_index_to_int_ptr::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(this, index).base), value.base, store_kind, Self::representation_for(this, element_type, true), write_barrier, memory_order, WasmArray::header_size_with_is_shared(is_shared), element_type.base.value_kind_size_log2(), matches!(kind, ArraySetOpKind::Initialize), TRUSTED_POINTER_NULL_TAG);
        V::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::representation_for(this, element_type, false);
        let index_scaled = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_shift_left(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(Self::array_index_to_int_ptr::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(this, index)),
            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(index_scaled),
            ConstOrV::<Word64, usize>::new(
                WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
        );
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::atomic_compare_exchange::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::atomic_rmw::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_array_length(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V<Word32> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::Explicit);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::TrapHandler);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_eager_frame_state(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union<WasmArray, WasmNull>>(array),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind = if implicit_null_check {
            LoadOpKind::trap_on_null().immutable()
        } else {
            LoadOpKind::tagged_base().immutable()
        };
        if *SharedFlag::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array.base,
            load_kind,
            Self::representation_for(this, WASM_I32.to_value_type(), true),
            offset_of!(WasmArray, length) as i32,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: V<Word32>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not::<
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(length),
                    ConstOrV::<Word32, u32>::new(WasmArray::max_length(array_type) as u32),
                ),
            ),
            trap_id::TRAP_ARRAY_TOO_LARGE,
        );
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length),
                            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size() as u32),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new((OBJECT_ALIGNMENT - 1) as u32),
                ),
            ),
            ConstOrV::<Word32, u32>::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::allocate::<
            WasmArray,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(padded_length),
                        ConstOrV::<Word32, u32>::new(WasmArray::header_size_with_is_shared(is_shared) as u32),
                    ),
                ),
            ),
            if *SharedFlag::to_bool(&raw const is_shared) { AllocationType::SharedOld } else { AllocationType::Young },
            if *SharedFlag::to_bool(&raw const is_shared) {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_map(
                if *SharedFlag::to_bool(&raw const is_shared) {
                    WriteBarrierKind::MapWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
                is_shared,
            ),
            V::<Any>::from_v::<Map>(rtt),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::root_constant_with_index::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::EmptyFixedArray),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_wasm_array_length(),
            V::<Any>::from_v::<Word32>(length),
        );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::finish_initialization::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
        );
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        this: *mut Self,
        rtt: V<Map>,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        let size = WasmStruct::size(struct_type);
        let mut s = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::allocate::<
            WasmStruct,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::new(size as usize),
            if *SharedFlag::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                AllocationType::SharedOld
            } else {
                AllocationType::Young
            },
            if *SharedFlag::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmStruct>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut s,
            &AccessBuilder::for_map(
                if *SharedFlag::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                    WriteBarrierKind::MapWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
                StructTypeBase::is_shared(struct_type as *const StructTypeBase),
            ),
            V::<Any>::from_v::<Map>(rtt),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::initialize_field_field_access::<WasmStruct>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut s,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::root_constant_with_index::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::EmptyFixedArray),
            ),
        );
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::finish_initialization::<
            WasmStruct,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut s);
        struct_value
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs =
            V::<FixedArray>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                wasm_instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
            ));
        let maybe_func_ref =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                func_refs,
                function_index as i32,
            );
        rt::object!(
            Label<LabelBase<false, WasmFuncRef>>,
            done = Label::<LabelBase<false, WasmFuncRef>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    maybe_func_ref,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    let from_builtin =
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::call_wasm_builtin::<
                            *const WasmRefFuncArguments,
                            WasmFuncRef,
                            WasmRefFunc,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &WasmRefFuncArguments {
                                wasm_instance,
                                function_index:
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant::<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        >,
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), function_index
                                    ),
                            },
                        );
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        (),
                        (),
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(from_builtin),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        (),
                        (),
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(V::<WasmFuncRef>::cast::<Object>(maybe_func_ref)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result_value =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase<false, WasmFuncRef>,
                TupleBoolV<V<WasmFuncRef>>,
                List1ReducerBase,
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result_value
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let instance_type = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Object>::from_v::<String>(string),
                SharedFlag::new(false),
            ),
        );
        let string_representation =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
            );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(string_representation),
                    ConstOrV::<Word32, u32>::new(kSeqStringTag),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<String>>::from_u(string),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            (),
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<String>>::from_u(
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::wasm_call_builtin_through_jumptable::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &TupleV::<V<String>>::from_u(string)
                ),
            ),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<V<String>>,
            List1ReducerBase,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(
            LoopLabelObject,
            dispatch = LoopLabelObject::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >(Self::asm(this), SourceLocation::current_if_debug())
        );
        // string
        // instance type
        // offset
        rt::object!(
            Label<LabelBaseObject<false, Word32>>,
            direct_string = Label::<LabelBaseObject<false, Word32>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(
                Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
            )
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        // string
        // offset
        // character width
        rt::object!(
            Label<LabelBaseObject<false, Word64>>,
            done = Label::<LabelBaseObject<false, Word64>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let original_type = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                original_string,
                SharedFlag::new(false),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_loop_label_ref::<
            LabelBaseObject<true, Word32>,
            LabelBaseBlockDataObject<true, Word32>,
            OptionalObject,
            *const TupleObjectWord32ConstOrV,
            TupleObjectWord32V,
            TupleObjectWord32ConstOrV,
            List1ReducerBase,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            List1ReducerBase,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            dispatch,
            &TupleObjectWord32ConstOrV::with_3_u_word32(original_string, original_type, 0),
        );
        let (mut run_loop_672, string, instance_type, offset) =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
                TupleBoolObjectWord32,
                List1ReducerBase,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, SourceLocation::current_if_debug()
            )
            .parts();
        while run_loop_672 {
            {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    thin_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        GraphVisitor<
                            WasmLoweringReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    cons_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        GraphVisitor<
                            WasmLoweringReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1ReducerBase,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(instance_type),
                                    ConstOrV::<Word32, u32>::new(IS_INDIRECT_STRING_MASK),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(IS_DIRECT_STRING_TAG as u32),
                        ),
                        BranchHint::None,
                    ),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(string, instance_type, offset),
                );
                // Handle indirect strings.
                let string_representation =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                    );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kThinStringTag),
                        ),
                        BranchHint::None,
                    ),
                    thin_string,
                    rt::zeroed!(tuple_0),
                );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kConsStringTag),
                        ),
                        BranchHint::None,
                    ),
                    cons_string,
                    rt::zeroed!(tuple_0),
                );
                // Sliced string.
                let new_offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::untag_smi::<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                                Smi,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                string,
                                &AccessBuilder::for_sliced_string_offset(),
                            ),
                        ),
                    ),
                );
                let parent = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_sliced_string_parent(),
                );
                let parent_type =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            parent,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    thin_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let actual = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_thin_string_actual(),
                );
                let actual_type =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            actual,
                            SharedFlag::new(false),
                        ),
                    );
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1ReducerBase,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(actual, actual_type, offset),
                );
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    cons_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let first = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_cons_string_first(),
                );
                let first_type =
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            first,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), List1ReducerBase>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(first, first_type, offset));
            }
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch);
            run_loop_672 = false;
        }
        {
            let (_, string, instance_type, offset) =
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                    LabelBaseObject<false, Word32>,
                    TupleBoolObjectWord32,
                    List1ReducerBase,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
            let is_onebyte = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_ENCODING_MASK),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(1),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(is_onebyte),
                        ConstOrV::<Word32, u32>::new(3),
                    ),
                ),
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    GraphVisitor<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                >(
                    Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            let string_representation =
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                );
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(string_representation),
                        ConstOrV::<Word32, u32>::new(kExternalStringTag),
                    ),
                    BranchHint::None,
                ),
                external,
                rt::zeroed!(tuple_0),
            );
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_shift_left(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(offset),
                        ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1ReducerBase,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                List1ReducerBase,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &{
                let a = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(final_offset),
                );
                TupleObjectWord64ConstOrV::with_3_u_object(string, a, charwidth_shift)
            });
            // External string.
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), external, SourceLocation::current_if_debug()
            )
            .parts();
            // offset
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1ReducerBase,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(UNCACHED_EXTERNAL_STRING_MASK),
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_object(string, 0, CHAR_WIDTH_BAILOUT_SENTINEL),
            );
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource =
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_external_pointer_from_object::<
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    field_access.offset,
                    field_access.external_pointer_tag,
                );
            let shifted_offset = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_shift_left(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(offset),
                ConstOrV::<Word32, u32>::from_v(charwidth_shift),
            );
            let final_offset_external = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(resource),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::change_int32_to_int_ptr(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(shifted_offset),
                    ),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1ReducerBase,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
                (),
                List1ReducerBase,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_smi(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::smi_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_int(0),
                    ),
                    final_offset_external,
                    charwidth_shift,
                ),
            );
        }
        let (_, base, final_offset, charwidth_shift) =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBaseObject<false, Word64>,
                TupleBoolObjectWord64,
                List1ReducerBase,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts();
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::make_tuple_initializer_list::<
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            initializer_list::of(&[
                V::<Any>::from_v::<Object>(base),
                V::<Any>::from_v::<Word64>(final_offset),
                V::<Any>::from_v::<Word32>(charwidth_shift),
            ]),
        )
        .base
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            V8_FLAGS.wasm_skip_null_checks.to_bool(),
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                if early_exit.result_value {
                    if early_exit.negated {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), condition, end_label, rt::zeroed!(tuple_0));
                    } else {
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            condition,
                            end_label,
                            rt::zeroed!(tuple_0),
                        );
                    }
                } else if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(condition),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, rt::zeroed!(tuple_0)
                );
            },
        );
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug())
        .parts();
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                GraphVisitor<
                    WasmLoweringReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >,
                >,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            false,
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1ReducerBase,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(condition),
                );
            },
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                List1ReducerBase,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    /// Same checks as reduce_wasm_type_check_rtt, jumping to {if_true} or {if_false}
    /// instead of producing a value.
    #[inline]
    pub unsafe fn branch_on_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt,
            config,
            false,
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                let target: *mut Block = if early_exit.result_value { if_true } else { if_false };
                if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::goto_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        target,
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::goto_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        target,
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::branch_2::<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(condition, hint),
                    if_true,
                    if_false,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn reject_non_wasm_object(
        this: *mut Self,
        map: V<Map>,
        result_label: *mut Label<LabelBase<false, Word32>>,
    ) {
        Self::emit_wasm_object_check(
            this,
            map,
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1ReducerBase,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    condition,
                    result_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
            },
        );
    }

    #[inline]
    pub unsafe fn trap_on_non_wasm_object(this: *mut Self, map: V<Map>, frame_state: OptionalV<EagerFrameState>) {
        Self::emit_wasm_object_check(
            this,
            map,
            move |condition: ConditionWithHint,
                  early_exit: EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >| {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(condition.condition()),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
            },
        );
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
    }

    #[inline]
    pub unsafe fn reduce_global_get(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        global: *const WasmGlobal,
    ) -> V<Any> {
        V::<Any>::from_op_index(Self::lower_global_set_or_get::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            this,
            instance,
            V::<Any>::from_op_index(OpIndex::invalid()),
            global,
            WasmLoweringReducerGlobalMode::Load,
        ))
    }

    #[inline]
    pub unsafe fn reduce_global_set(
        this: *mut Self,
        instance: V<WasmTrustedInstanceData>,
        value: V<Any>,
        global: *const WasmGlobal,
    ) -> OpIndex {
        Self::lower_global_set_or_get::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(this, instance, value, global, WasmLoweringReducerGlobalMode::Store)
    }

    #[inline]
    pub unsafe fn reduce_root_constant(this: *mut Self, index: RootIndex) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root_register::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this))),
            LoadOpKind::raw_aligned().immutable(),
            MemoryRepresentation::any_uncompressed_tagged(),
            IsolateData::root_slot_offset(index),
        )
    }

    #[inline]
    pub unsafe fn reduce_is_root_constant(this: *mut Self, object: OpIndex, index: RootIndex) -> V<Word32> {
        if RootsTable::is_read_only(index) {
            let root = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_word_ptr_to_tagged_object_word64::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint_ptr_constant::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), crate::static_roots::AddressOf(index) as usize)));
            return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<MaybeObject>::from_op_index(object),
                V::<MaybeObject>::from_v::<Object>(root),
            );
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<MaybeObject>::from_op_index(object),
            V::<MaybeObject>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::root_constant_with_index::<
                    StringEscapeAnalysisReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), index),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_null(this: *mut Self, type_: ValueType) -> OpIndex {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_root_constant(this, index)
    }

    #[inline]
    pub unsafe fn reduce_is_null(this: *mut Self, object: OpIndex, type_: ValueType) -> V<Word32> {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        Self::reduce_is_root_constant(this, object, index)
    }

    #[inline]
    pub unsafe fn reduce_assert_not_null(
        this: *mut Self,
        object: V<Object>,
        frame_state: OptionalV<EagerFrameState>,
        type_: ValueType,
        trap_id: TrapId,
    ) -> V<Object> {
        if trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if V8_FLAGS.wasm_skip_null_checks.to_bool() {
                return object;
            }
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi (anyref, externref, exnref) or
            // (3) null checks for the object's type must check for JS null.
            let use_explicit_check = matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || type_.base.can_be_i31()
                || is_subtype_of_value_type(
                    WASM_EXN_REF.as_non_null().base.to_value_type(),
                    type_.as_non_shared(),
                    (*this).module,
                )
                || !type_.base.use_wasm_null();
            if !use_explicit_check {
                let mut load_kind = LoadOpKind::trap_on_null();
                if *SharedFlag::to_bool(&type_.base.is_shared()) {
                    load_kind = load_kind.shared_base();
                }
                if !V8_FLAGS.wasm_stringref.to_bool()
                    || !is_subtype_of_value_type(
                        WASM_STRING_REF.as_non_null().base.to_value_type(),
                        type_.as_non_shared(),
                        (*this).module,
                    )
                {
                    load_kind = load_kind.immutable();
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object.base,
                    load_kind,
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                );
                return object;
            }
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_eager_frame_state(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    type_,
                ),
            ),
            frame_state,
            trap_id,
        );
        object
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon(this: *mut Self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> {
        let map_offset = FixedArray::offset_of_data_start_fixed_array()
            .wrapping_add((type_index.base.index as i32).wrapping_mul(TAGGED_SIZE));
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            rtts.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::any_tagged(),
            map_offset,
        ))
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_check(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_check_rtt(this, object, rtt, config)
        } else {
            Self::reduce_wasm_type_check_abstract::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(this, object, config)
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        this: *mut Self,
        ig_index: V<Word32>,
        check: *const WasmTypeCheckOp,
    ) -> V<Word32> {
        if Self::should_lower_into_branch::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
            this,
            ig_index.base,
            check,
        ) {
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph_wasm_type_check_op_index_2::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
            StringEscapeAnalysisReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ig_index.base,
            check,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let check =
            Operation::try_cast::<WasmTypeCheckOp, { OperationT::<WasmTypeCheckOp>::OPCODE as u8 }>(Graph::get(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::input_graph(Self::asm(this)),
                BranchOp::condition(branch).base,
            ));
        if check.is_null()
            || !Self::should_lower_into_branch::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
                this,
                BranchOp::condition(branch).base,
                check,
            )
        {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::reduce_input_graph_branch(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                ig_index.base,
                branch,
            ));
        }
        // The type check was skipped when visiting it.
        Self::branch_on_wasm_type_check_rtt(
            this,
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph_v::<
                Object,
                false,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), WasmTypeCheckOp::object(check), -1),
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph_v::<
                Map,
                false,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), WasmTypeCheckOp::rtt(check).value(), -1
            ),
            (*check).config,
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                (*branch).if_true,
            ),
            GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::map_to_new_graph(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                (*branch).if_false,
            ),
            (*branch).hint,
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_cast(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        if rtt.base.has_value() {
            Self::reduce_wasm_type_cast_rtt(this, object, rtt, frame_state, config)
        } else {
            Self::reduce_wasm_type_cast_abstract::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(this, object, frame_state, config)
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end_label = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            null_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            smi_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            int_to_smi_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            heap_number_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            custom_map_wrapper_label =
                Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            goto_if_4!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        WASM_EXTERN_REF.base.to_value_type()
                    ),
                    BranchHint::None
                ),
                null_label
            );
        }
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object
                ),
                BranchHint::None
            ),
            smi_label
        );
        // We don't need to mark the object as potentially-shared because we put
        // TSan annotations on the any->extern conversion.
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::HEAP_NUMBER_TYPE,
                    SharedFlag::new(false)
                ),
                BranchHint::None
            ),
            heap_number_label
        );
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                    SharedFlag::new(false)
                ),
                BranchHint::None
            ),
            custom_map_wrapper_label
        );
        // For anything else, just pass through the value.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        if is_nullable {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), null_label, SourceLocation::current_if_debug()
            )
            .parts();
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBase<false, Object>,
                *const TupleV<V<Object>>,
                TupleV<V<Object>>,
                TupleV<V<Object>>,
                (),
                (),
                (),
                (),
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                end_label,
                &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::null::<
                        StringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), WASM_ANY_REF.base.to_value_type()
                    ),
                ),
            );
        }
        // Canonicalize SMI.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), smi_label, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        // Convert HeapNumber to SMI if possible.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_number_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let float_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapNumber>::cast::<Object>(object),
        );
        // Check range of float value.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64_2::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MIN_VALUE as f64
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64_2::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), INT31_MAX_VALUE as f64
                        ),
                    ),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                ),
                BranchHint::None,
            ),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is -0.
        let float_bits = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_float64_to_word64(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Float64, f64>::from_v(float_value),
        );
        let is_minus_zero = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(float_bits),
            ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(is_minus_zero, BranchHint::None),
            end_label,
            &TupleV::<V<Object>>::from_u(object),
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(float_value));
        goto_if_4!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(float_value),
                    ConstOrV::<Float64, f64>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(int_value)
                        )
                    )
                ),
                BranchHint::None
            ),
            int_to_smi_label
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, &TupleV::<V<Object>>::from_u(object)
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), int_to_smi_label, SourceLocation::current_if_debug()
        )
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<Smi>, Smi>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(int_value),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            custom_map_wrapper_label,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let custom_map = V::<WasmCustomMap>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMapWrapper, wrapped) as i32,
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end_label,
            &TupleV::<V<Object>>::from_u_2::<V<WasmCustomMap>, WasmCustomMap>(custom_map),
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase<false, Object>,
                TupleBoolV<V<Object>>,
                List1MachineLoweringReducer,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            end = Label::<LabelBase<false, Object>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if is_nullable {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, WASM_ANY_REF.base.to_value_type()), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            (),
                            (),
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            end,
                            &TupleV::<V<Object>>::from_u_2::<V<HeapObject>, HeapObject>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::null::<
                                    StringEscapeAnalysisReducer,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    WASM_EXTERN_REF.base.to_value_type(),
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // TODO(jkummerow): Would be nice if we had type information to decide
        // which checks are necessary.
        // Perhaps move this lowering to the WasmGCTypedOptimizationReducer?
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        let maybe_shared = SharedFlag::new(V8_FLAGS.wasm_shared.to_bool());
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::has_instance_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    instance_types::WASM_CUSTOM_MAP_TYPE,
                    maybe_shared,
                ),
                BranchHint::None,
            ),
            end,
            &TupleV::<V<Object>>::from_u(object),
        );
        // For WasmCustomMaps, fetch or allocate their JS wrapper.
        let maybe_wrapper =
            V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    maybe_wrapper,
                    WASM_EXTERN_REF.base.to_value_type(),
                ),
                BranchHint::False,
            ),
            end,
            &TupleV::<V<Object>>::from_u(maybe_wrapper),
        );
        let wrapper: V<JSObject> = if matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::Wasm
        ) {
            V::<JSObject>::from_op_index(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::wasm_call_runtime::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::phase_zone(Self::asm(this)),
                    FunctionId::WasmExternConvertAny,
                    initializer_list::of(&[object.base]),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ),
                    CanThrow::new(true),
                ),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_wasm_extern_convert_any::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
                &WasmExternConvertAnyArguments { object },
            )
        };
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end,
            &TupleV::<V<Object>>::from_u_2::<V<JSObject>, JSObject>(wrapper),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_wasm_type_annotation(this: *mut Self, value: V<Object>, type_: ValueType) -> V<Object> {
        // Remove type annotation operations as they are not needed any more.
        value
    }

    #[inline]
    pub unsafe fn reduce_struct_get(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
        memory_order: optional<u8>,
    ) -> V<Any> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_eager_frame_state(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if *SharedFlag::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
            load_kind = load_kind.shared_base();
        }
        if field_index == StructGetOp::DESC_FIELD_INDEX {
            // Can't use {LoadMapField} because that doesn't support specifying
            // {LoadOp::Kind::trap_on_null}.
            let map =
                V::<Map>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object.base,
                    load_kind.immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    offset_of!(HeapObject, map) as i32,
                ));
            if *SharedFlag::to_bool(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                unimplemented!();
            }
            if V8_FLAGS.wasm_merged_descriptors.to_bool() {
                return V::from_v::<Map>(map);
            }
            return V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                map.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(Map, instance_descriptors) as i32,
            ));
        }
        if !StructTypeBase::mutability(type_ as *const StructTypeBase, field_index as u32) {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            // TODO(mliedtke): Support acquire release semantics if specified as the
            // memory order.
            load_kind = load_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), is_signed);
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object.base,
            load_kind,
            repr,
            WasmStruct::field_offset(type_, field_index),
        ))
    }

    #[inline]
    pub unsafe fn reduce_struct_set(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: V<Any>,
        frame_state: OptionalV<EagerFrameState>,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: StructSetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_eager_frame_state(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut store_kind: LoadOpKind =
            if implicit_null_check { LoadOpKind::trap_on_null() } else { LoadOpKind::tagged_base() };
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), true);
        // TODO(jkummerow): Be smarter when selecting the WriteBarrierKind:
        //  - if {value} is always an i31: NoWriteBarrier
        //  - if {value} is never an i31: PointerWriteBarrier
        // And apply the same logic to array_set.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_atomic_memory_order::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object.base,
            value.base,
            store_kind,
            repr,
            write_barrier,
            memory_order,
            WasmStruct::field_offset(type_, field_index),
            0,
            matches!(kind, StructSetOpKind::Initialize),
            TRUSTED_POINTER_NULL_TAG,
        );
        V::from_op_index(OpIndex::invalid())
    }

    #[inline]
    pub unsafe fn reduce_struct_atomic_rmw(
        this: *mut Self,
        object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        type_: *const StructType,
        type_index: ModuleTypeIndex,
        field_index: i32,
        null_check: CheckForNull,
        memory_order: AtomicMemoryOrder,
    ) -> V<Word> {
        let pair { first: explicit_null_check, second: implicit_null_check } =
            Self::null_checks_for_struct_op(this, null_check, field_index);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let repr = Self::representation_for(this, StructType::field(type_, field_index as u32), false);
        let offset =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                WasmStruct::field_offset(type_, field_index).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            );
        let kind: MemoryAccessKind =
            if implicit_null_check { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal };
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            V::<Word>::from_op_index(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::atomic_compare_exchange::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Any>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                    offset,
                    expected.value(),
                    value,
                    repr.to_register_representation(),
                    repr,
                    kind,
                    RegisterRepresentation::tagged(),
                ),
            )
        } else {
            V::<Word>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::atomic_rmw::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union3<WasmStruct, WasmCustomMap, WasmNull>>(object),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                kind,
                RegisterRepresentation::tagged(),
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_array_get(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        array_type: *const ArrayType,
        is_signed: bool,
        memory_order: optional<u8>,
        shared_base: SharedFlag,
    ) -> V<Any> {
        let is_mutable = (*array_type).base.mutability();
        let mut load_kind = LoadOpKind::tagged_base();
        if !is_mutable {
            load_kind = load_kind.immutable();
        }
        if memory_order.base.base.base.base.base.has_value() {
            load_kind = load_kind.atomic();
        }
        if *SharedFlag::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array.base,
            OptionalOpIndex::from_op_index(
                Self::array_index_to_int_ptr::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, index)
                .base,
            ),
            load_kind,
            Self::representation_for(this, (*array_type).element_type(), is_signed),
            WasmArray::header_size_with_is_shared((*array_type).base.is_shared()),
            (*array_type).element_type().base.value_kind_size_log2(),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_array_set(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: V<Any>,
        element_type: ValueType,
        is_shared: SharedFlag,
        mut memory_order: optional<u8>,
        write_barrier: WriteBarrierKind,
        kind: ArraySetOpKind,
    ) -> V<None_> {
        // TODO(rezvan): We do not support AcqRel memory order for non-memory
        // instructions currently.
        if eq_x_v(&raw const memory_order, &atomic_memory_order::ACQ_REL) {
            memory_order = optional::<u8>::from_v(atomic_memory_order::SEQ_CST);
        }
        let mut store_kind = LoadOpKind::tagged_base();
        if memory_order.base.base.base.base.base.has_value() {
            store_kind = store_kind.atomic();
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_optional_op_index_atomic_memory_order::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array.base,
            OptionalOpIndex::from_op_index(
                Self::array_index_to_int_ptr::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, index)
                .base,
            ),
            value.base,
            store_kind,
            Self::representation_for(this, element_type, true),
            write_barrier,
            memory_order,
            WasmArray::header_size_with_is_shared(is_shared),
            element_type.base.value_kind_size_log2(),
            matches!(kind, ArraySetOpKind::Initialize),
            TRUSTED_POINTER_NULL_TAG,
        );
        V::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_array_atomic_rmw(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        index: V<Word32>,
        value: OpIndex,
        expected: OptionalOpIndex,
        bin_op: AtomicRMWOpBinOp,
        element_type: ValueType,
        is_shared: SharedFlag,
        memory_order: AtomicMemoryOrder,
    ) -> OpIndex {
        let repr = Self::representation_for(this, element_type, false);
        let index_scaled = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(Self::array_index_to_int_ptr::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(this, index)),
            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size_log2() as u32),
        );
        let offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(index_scaled),
            ConstOrV::<Word64, usize>::new(
                WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
        );
        if matches!(bin_op, AtomicRMWOpBinOp::CompareExchange) {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::atomic_compare_exchange::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                expected.value(),
                value,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::atomic_rmw::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Any>::from_v::<Union<WasmArray, WasmNull>>(array),
                offset,
                value,
                bin_op,
                repr.to_register_representation(),
                repr,
                MemoryAccessKind::Normal,
                RegisterRepresentation::tagged(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_array_length(
        this: *mut Self,
        array: V<Union<WasmArray, WasmNull>>,
        frame_state: OptionalV<EagerFrameState>,
        null_check: CheckForNull,
        shared_base: SharedFlag,
    ) -> V<Word32> {
        let explicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::Explicit);
        let implicit_null_check = matches!(null_check, CheckForNull::WithNullCheck)
            && matches!((*this).null_check_strategy, NullCheckStrategy::TrapHandler);
        if explicit_null_check {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_eager_frame_state(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union<WasmArray, WasmNull>>(array),
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                ),
                frame_state,
                trap_id::TRAP_NULL_DEREFERENCE,
            );
        }
        let mut load_kind: LoadOpKind = if implicit_null_check {
            LoadOpKind::trap_on_null().immutable()
        } else {
            LoadOpKind::tagged_base().immutable()
        };
        if *SharedFlag::to_bool(&raw const shared_base) {
            load_kind = load_kind.shared_base();
        }
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            array.base,
            load_kind,
            Self::representation_for(this, WASM_I32.to_value_type(), true),
            offset_of!(WasmArray, length) as i32,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: V<Word32>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(length),
                    ConstOrV::<Word32, u32>::new(WasmArray::max_length(array_type) as u32),
                ),
            ),
            trap_id::TRAP_ARRAY_TOO_LARGE,
        );
        let element_type = (*array_type).element_type();
        let is_shared = (*array_type).base.is_shared();
        // round_up(length * value_size, OBJECT_ALIGNMENT) =
        //   RoundDown(length * value_size + OBJECT_ALIGNMENT - 1,
        //             OBJECT_ALIGNMENT);
        let padded_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length),
                            ConstOrV::<Word32, u32>::new(element_type.base.value_kind_size() as u32),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new((OBJECT_ALIGNMENT - 1) as u32),
                ),
            ),
            ConstOrV::<Word32, u32>::new(-OBJECT_ALIGNMENT as u32),
        );
        let mut a = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            WasmArray,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(padded_length),
                        ConstOrV::<Word32, u32>::new(WasmArray::header_size_with_is_shared(is_shared) as u32),
                    ),
                ),
            ),
            if *SharedFlag::to_bool(&raw const is_shared) { AllocationType::SharedOld } else { AllocationType::Young },
            if *SharedFlag::to_bool(&raw const is_shared) {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // TODO(14108): The map and empty fixed array initialization should be an
        // immutable store.
        // not used for stores
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_map(
                if *SharedFlag::to_bool(&raw const is_shared) {
                    WriteBarrierKind::MapWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
                is_shared,
            ),
            V::<Any>::from_v::<Map>(rtt),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::root_constant_with_index::<
                    StringEscapeAnalysisReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::EmptyFixedArray),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut a,
            &AccessBuilder::for_wasm_array_length(),
            V::<Any>::from_v::<Word32>(length),
        );
        // Note: Only the array header initialization is finished here, the elements
        // still need to be initialized by other code.
        let array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization::<
            WasmArray,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut a);
        array
    }

    #[inline]
    pub unsafe fn reduce_wasm_allocate_struct(
        this: *mut Self,
        rtt: V<Map>,
        struct_type: *const StructType,
        type_index: ModuleTypeIndex,
    ) -> V<WasmStruct> {
        // Only the WasmAllocateDescriptorStruct builtin can allocate descriptors.
        let size = WasmStruct::size(struct_type);
        let mut s = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            WasmStruct,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::new(size as usize),
            if *SharedFlag::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                AllocationType::SharedOld
            } else {
                AllocationType::Young
            },
            if *SharedFlag::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                AllocationAlignment::DoubleAligned
            } else {
                AllocationAlignment::TaggedAligned
            },
        );
        // Objects allocated into old-space need a write barrier for initialization.
        // not used for stores
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmStruct>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut s,
            &AccessBuilder::for_map(
                if *SharedFlag::to_bool(&StructTypeBase::is_shared(struct_type as *const StructTypeBase)) {
                    WriteBarrierKind::MapWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
                StructTypeBase::is_shared(struct_type as *const StructTypeBase),
            ),
            V::<Any>::from_v::<Map>(rtt),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<WasmStruct>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut s,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<HeapObject>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::root_constant_with_index::<
                    StringEscapeAnalysisReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RootIndex::EmptyFixedArray),
            ),
        );
        // Note: Struct initialization isn't finished here, the user defined fields
        // still need to be initialized by other operations.
        let struct_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization::<
            WasmStruct,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut s);
        struct_value
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_ref_func(
        this: *mut Self,
        wasm_instance: V<WasmTrustedInstanceData>,
        function_index: u32,
    ) -> V<WasmFuncRef> {
        let func_refs =
            V::<FixedArray>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                wasm_instance.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
            ));
        let maybe_func_ref =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_fixed_array_element(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                func_refs,
                function_index as i32,
            );
        rt::object!(
            Label<LabelBase<false, WasmFuncRef>>,
            done = Label::<LabelBase<false, WasmFuncRef>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    maybe_func_ref,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    let from_builtin =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_wasm_builtin::<
                            *const WasmRefFuncArguments,
                            WasmFuncRef,
                            WasmRefFunc,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &WasmRefFuncArguments {
                                wasm_instance,
                                function_index:
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                        >,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                List1MachineLoweringReducer,
                                            >,
                                        >,
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), function_index
                                    ),
                            },
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        (),
                        (),
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(from_builtin),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, WasmFuncRef>,
                        *const TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        TupleV<V<WasmFuncRef>>,
                        (),
                        (),
                        (),
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<WasmFuncRef>>::from_u(V::<WasmFuncRef>::cast::<Object>(maybe_func_ref)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result_value =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase<false, WasmFuncRef>,
                TupleBoolV<V<WasmFuncRef>>,
                List1MachineLoweringReducer,
                StringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result_value
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<String>(string),
                    SharedFlag::new(false),
                ),
            );
        let string_representation =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(string_representation),
                    ConstOrV::<Word32, u32>::new(kSeqStringTag),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<String>>::from_u(string),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<V<String>>,
            TupleV<V<String>>,
            TupleV<V<String>>,
            (),
            (),
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<String>>::from_u(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::wasm_call_builtin_through_jumptable::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &TupleV::<V<String>>::from_u(string)
                ),
            ),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<V<String>>,
            List1MachineLoweringReducer,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex {
        // string
        // instance type
        // offset
        rt::object!(
            LoopLabelObject,
            dispatch = LoopLabelObject::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                StringEscapeAnalysisReducer,
            >(Self::asm(this), SourceLocation::current_if_debug())
        );
        // string
        // instance type
        // offset
        rt::object!(
            Label<LabelBaseObject<false, Word32>>,
            direct_string =
                Label::<LabelBaseObject<false, Word32>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves,
        // this pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address
        // and any slice offset. The third, "character width", is a shift width,
        // i.e. it is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        // string
        // offset
        // character width
        rt::object!(
            Label<LabelBaseObject<false, Word64>>,
            done = Label::<LabelBaseObject<false, Word64>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let original_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    original_string,
                    SharedFlag::new(false),
                ),
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<
            LabelBaseObject<true, Word32>,
            LabelBaseBlockDataObject<true, Word32>,
            OptionalObject,
            *const TupleObjectWord32ConstOrV,
            TupleObjectWord32V,
            TupleObjectWord32ConstOrV,
            List1MachineLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            dispatch,
            &TupleObjectWord32ConstOrV::with_3_u_word32(original_string, original_type, 0),
        );
        let (mut run_loop_672, string, instance_type, offset) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
                TupleBoolObjectWord32,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, SourceLocation::current_if_debug()
            )
            .parts();
        while run_loop_672 {
            {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    thin_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    cons_string = Label::<LabelBase_2<false>>::construct_assembler::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                    >(
                        Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1MachineLoweringReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(instance_type),
                                    ConstOrV::<Word32, u32>::new(IS_INDIRECT_STRING_MASK),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(IS_DIRECT_STRING_TAG as u32),
                        ),
                        BranchHint::None,
                    ),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(string, instance_type, offset),
                );
                // Handle indirect strings.
                let string_representation =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                    );
                goto_if_4!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kThinStringTag)
                        ),
                        BranchHint::None
                    ),
                    thin_string
                );
                goto_if_4!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(string_representation),
                            ConstOrV::<Word32, u32>::new(kConsStringTag)
                        ),
                        BranchHint::None
                    ),
                    cons_string
                );
                // Sliced string.
                let new_offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(offset),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                Smi,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                string,
                                &AccessBuilder::for_sliced_string_offset(),
                            ),
                        ),
                    ),
                );
                let parent = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_sliced_string_parent(),
                );
                let parent_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            parent,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(parent, parent_type, new_offset));
                // Thin string.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    thin_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let actual = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_thin_string_actual(),
                );
                let actual_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            actual,
                            SharedFlag::new(false),
                        ),
                    );
                // ThinStrings always reference (internalized) direct strings.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBaseObject<false, Word32>,
                    *const TupleObjectWord32ConstOrV,
                    TupleObjectWord32V,
                    TupleObjectWord32ConstOrV,
                    List1MachineLoweringReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    &TupleObjectWord32ConstOrV::with_3_u_object(actual, actual_type, offset),
                );
                // Flat cons string. (Non-flat cons strings are ruled out by
                // string.as_wtf16.)
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    cons_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let first = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    &AccessBuilder::for_cons_string_first(),
                );
                let first_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            first,
                            SharedFlag::new(false),
                        ),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBaseObject<true, Word32>, LabelBaseBlockDataObject<true, Word32>, OptionalObject, *const TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord32ConstOrV, List1MachineLoweringReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch, &TupleObjectWord32ConstOrV::with_3_u_object(first, first_type, offset));
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_loop::<
                LabelBaseObject<true, Word32>,
                LabelBaseBlockDataObject<true, Word32>,
                OptionalObject,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), dispatch);
            run_loop_672 = false;
        }
        {
            let (_, string, instance_type, offset) =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBaseObject<false, Word32>,
                    TupleBoolObjectWord32,
                    List1MachineLoweringReducer,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    direct_string,
                    SourceLocation::current_if_debug(),
                )
                .parts();
            let is_onebyte = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_ENCODING_MASK),
            );
            // Char width shift is 1 - (is_onebyte).
            let charwidth_shift = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(1),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(is_onebyte),
                        ConstOrV::<Word32, u32>::new(3),
                    ),
                ),
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external = Label::<LabelBase_2<false>>::construct_assembler::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                >(
                    Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                )
            );
            let string_representation =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
                );
            goto_if_4!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(string_representation),
                        ConstOrV::<Word32, u32>::new(kExternalStringTag)
                    ),
                    BranchHint::None
                ),
                external
            );
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let final_offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::new(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG) as u32),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(offset),
                        ConstOrV::<Word32, u32>::from_v(charwidth_shift),
                    ),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &{
                let a = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(final_offset),
                );
                TupleObjectWord64ConstOrV::with_3_u_object(string, a, charwidth_shift)
            });
            // External string.
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), external, SourceLocation::current_if_debug()
            )
            .parts();
            // offset
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(UNCACHED_EXTERNAL_STRING_MASK),
                    ),
                    BranchHint::None,
                ),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_object(string, 0, CHAR_WIDTH_BAILOUT_SENTINEL),
            );
            let field_access = AccessBuilder::for_external_string_resource_data();
            let resource =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_external_pointer_from_object::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    string,
                    field_access.offset,
                    field_access.external_pointer_tag,
                );
            let shifted_offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(offset),
                ConstOrV::<Word32, u32>::from_v(charwidth_shift),
            );
            let final_offset_external =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(resource),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(shifted_offset),
                        ),
                    ),
                );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBaseObject<false, Word64>,
                *const TupleObjectWord64ConstOrV,
                TupleObjectWord64V,
                TupleObjectWord64ConstOrV,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleObjectWord64ConstOrV::with_3_u_word64_smi(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_int(0),
                    ),
                    final_offset_external,
                    charwidth_shift,
                ),
            );
        }
        let (_, base, final_offset, charwidth_shift) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBaseObject<false, Word64>,
                TupleBoolObjectWord64,
                List1MachineLoweringReducer,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::make_tuple_initializer_list::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            initializer_list::of(&[
                V::<Any>::from_v::<Object>(base),
                V::<Any>::from_v::<Word64>(final_offset),
                V::<Any>::from_v::<Word32>(charwidth_shift),
            ]),
        )
        .base
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_type_cast_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        frame_state: OptionalV<EagerFrameState>,
        config: WasmTypeCheckConfig,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase_2<false>>,
            end_label = Label::<LabelBase_2<false>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(jkummerow): Consider using a trapping map load instead of the null
        // check, and adjusting its message to be "illegal cast" instead of "null
        // deref".
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            V8_FLAGS.wasm_skip_null_checks.to_bool(),
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                if early_exit.result_value {
                    if early_exit.negated {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), condition, end_label, rt::zeroed!(tuple_0));
                    } else {
                        goto_if_4!(this, condition, end_label);
                    }
                } else if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_eager_frame_state(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(condition.condition()),
                        frame_state,
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(condition),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, rt::zeroed!(tuple_0)
                );
            },
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug())
        .parts();
        object
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: OptionalV<Map>,
        config: WasmTypeCheckConfig,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            end_label = Label::<LabelBase<false, Word32>>::construct_assembler::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphVisitor<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            >(Self::asm(this), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt.value(),
            config,
            false,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        end_label,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_bool(early_exit.result_value),
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    end_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(condition),
                );
            },
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase<false, Word32>,
                TupleBoolV<V<Word32>>,
                List1MachineLoweringReducer,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end_label, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn branch_on_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) {
        Self::emit_wasm_type_check_rtt(
            this,
            object,
            rtt,
            config,
            false,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                let target: *mut Block = if early_exit.result_value { if_true } else { if_false };
                if early_exit.negated {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::goto_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        target,
                    );
                } else {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::goto_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        condition,
                        target,
                    );
                }
            },
            move |condition: V<Word32>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::branch_2::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(condition, hint),
                    if_true,
                    if_false,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn reject_non_wasm_object(
        this: *mut Self,
        map: V<Map>,
        result_label: *mut Label<LabelBase<false, Word32>>,
    ) {
        Self::emit_wasm_object_check(
            this,
            map,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    condition,
                    result_label,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
            },
        );
    }

    #[inline]
    pub unsafe fn trap_on_non_wasm_object(this: *mut Self, map: V<Map>, frame_state: OptionalV<EagerFrameState>) {
        Self::emit_wasm_object_check(
            this,
            map,
            move |condition: ConditionWithHint, early_exit: EarlyExitConfig<StringEscapeAnalysisReducer>| {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(condition.condition()),
                    frame_state,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
            },
        );
    }
}

pub const IS_DIRECT_STRING_TAG: i32 = 0;

impl
    WasmLoweringReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
        >,
    >
{
    /// Checks that {map} is the map of a Wasm object (one of the Wasm object
    /// instance types, or a WasmCustomMap); otherwise, the type check fails: this
    /// early exit is passed to {early_exit_handler} (see emit_wasm_type_check_rtt).
    #[inline]
    pub unsafe fn emit_wasm_object_check(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: impl Fn(
            ConditionWithHint,
            EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        ) + Copy,
    ) {
        let instance_type = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >::asm(this)),
            map,
        );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_sub(
            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >::asm(this)),
            ConstOrV::<Word32, u32>::from_v(instance_type),
            ConstOrV::<Word32, u32>::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::uint32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                                        MachineOptimizationReducer<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                            >,
                                        >,
                                    >::asm(
                                        this
                                    )),
                                    ConstOrV::<Word32, u32>::new(
                                        (instance_types::LAST_WASM_OBJECT_TYPE as u32)
                                            .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                    ),
                                    ConstOrV::<Word32, u32>::from_v(comparison_value),
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    early_exit_handler(
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(comparison_value),
                                ConstOrV::<Word32, u32>::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as u32)
                                        .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        EarlyExitConfig::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        > {
                            negated: true,
                            result_value: false,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    /// Emits the checks of a type check or cast against {rtt}. Each check that
    /// can determine the result early is passed to {early_exit_handler}, with its
    /// condition and an EarlyExitConfig. The last comparison, which determines
    /// the result otherwise, is passed to {result_handler}.
    /// With {skip_failing_null_check}, there is no check for null when null
    /// fails the type check (for casts with --wasm-skip-null-checks).
    #[inline]
    pub unsafe fn emit_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(
            ConditionWithHint,
            EarlyExitConfig<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        ) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    ) {
        let rtt_depth = get_subtyping_depth((*this).module, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::ANY);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::new(
            V8_FLAGS.wasm_shared.to_bool()
                && (*SharedFlag::to_bool(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::ANY)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module, config.to.ref_index()))
                && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly));
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            early_exit_handler(
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_null_assembler(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::asm(this)),
                        object,
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                    BranchHint::False,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: false,
                    result_value: config.to.base.is_nullable(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            result_handler(if object_can_be_i31 {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >::asm(this)),
                            object,
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
            } else {
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_2(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >::asm(this)),
                    1,
                )
            });
            return;
        }
        if object_can_be_i31 {
            early_exit_handler(
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::asm(this)),
                        object,
                    ),
                    BranchHint::None,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: false,
                    result_value: config.to.base.can_be_i31(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        let map = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >::asm(this)),
            object,
            shared_base,
        );
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            result_handler(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >::asm(this)),
                V::<MaybeObject>::from_v::<Map>(map),
                V::<MaybeObject>::from_v::<Map>(rtt),
            ));
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check(this, map, early_exit_handler);
            }
            let maybe_match = Self::load_immediate_super_rtt::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(this, map);
            result_handler(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >::asm(this)),
                V::<MaybeObject>::from_v::<Object>(maybe_match),
                V::<MaybeObject>::from_v::<Map>(rtt),
            ));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            early_exit_handler(
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(rtt),
                    ),
                    BranchHint::True,
                ),
                EarlyExitConfig::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                > {
                    negated: false,
                    result_value: true,
                    _of: std::marker::PhantomData,
                },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check(this, map, early_exit_handler);
            }
            let type_info = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load_wasm_type_info(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >::asm(this)),
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::untag_smi::<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >::asm(this)),
                    V::<Smi>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >::asm(this)),
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
                early_exit_handler(
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >::asm(this)),
                            ConstOrV::<Word32, u32>::new(rtt_depth as u32),
                            ConstOrV::<Word32, u32>::from_v(supertypes_length),
                        ),
                        BranchHint::True,
                    ),
                    EarlyExitConfig::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    > {
                        negated: true,
                        result_value: false,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            let maybe_match =
                V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                    >::asm(this)),
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
                ));
            result_handler(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                >::asm(this)),
                V::<MaybeObject>::from_v::<Object>(maybe_match),
                V::<MaybeObject>::from_v::<Map>(rtt),
            ));
        }
    }
}

impl WasmLoweringReducer<StringEscapeAnalysisReducer> {
    #[inline]
    pub unsafe fn emit_wasm_object_check(
        this: *mut Self,
        map: V<Map>,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<StringEscapeAnalysisReducer>) + Copy,
    ) {
        let instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
                map,
            );
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(instance_type),
            ConstOrV::<Word32, u32>::new(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                            this,
                        )),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(
                                WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this),
                            ),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<
                                        StringEscapeAnalysisReducer,
                                    >::asm(
                                        this
                                    )),
                                    ConstOrV::<Word32, u32>::new(
                                        (instance_types::LAST_WASM_OBJECT_TYPE as u32)
                                            .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                    ),
                                    ConstOrV::<Word32, u32>::from_v(comparison_value),
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    early_exit_handler(
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(
                                    WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this),
                                ),
                                ConstOrV::<Word32, u32>::from_v(comparison_value),
                                ConstOrV::<Word32, u32>::new(
                                    (instance_types::WASM_CUSTOM_MAP_TYPE as u32)
                                        .wrapping_sub(instance_types::FIRST_WASM_OBJECT_TYPE as u32),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        EarlyExitConfig::<StringEscapeAnalysisReducer> {
                            negated: true,
                            result_value: false,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn emit_wasm_type_check_rtt(
        this: *mut Self,
        object: V<Object>,
        rtt: V<Map>,
        config: WasmTypeCheckConfig,
        skip_failing_null_check: bool,
        early_exit_handler: impl Fn(ConditionWithHint, EarlyExitConfig<StringEscapeAnalysisReducer>) + Copy,
        result_handler: impl Fn(V<Word32>) + Copy,
    ) {
        let rtt_depth = get_subtyping_depth((*this).module, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::ANY);
        // Non-shared anyref may contain shared objects.
        let shared_base = SharedFlag::new(
            V8_FLAGS.wasm_shared.to_bool()
                && (*SharedFlag::to_bool(&config.from.base.is_shared())
                    || config.from.base.is_reference_to(generic_kind::ANY)),
        );
        let only_needs_not_smi_check = !config.to.base.can_be_i31()
            && is_heap_subtype_of(config.from.as_non_i31().heap_type(), config.to.heap_type(), (*this).module)
            && !(TypeDefinition::has_descriptor(WasmModule::type_((*this).module, config.to.ref_index()))
                && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly));
        if config.from.base.is_nullable()
            && if config.to.base.is_nullable() { !only_needs_not_smi_check } else { !skip_failing_null_check }
        {
            early_exit_handler(
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                            this,
                        )),
                        object,
                        WASM_ANY_REF.base.to_value_type(),
                    ),
                    BranchHint::False,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> {
                    negated: false,
                    result_value: config.to.base.is_nullable(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        if only_needs_not_smi_check {
            result_handler(if object_can_be_i31 {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                        this,
                    )),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(
                                WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this),
                            ),
                            object,
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0),
                )
            } else {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_3(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                        this,
                    )),
                    1,
                )
            });
            return;
        }
        if object_can_be_i31 {
            early_exit_handler(
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                            this,
                        )),
                        object,
                    ),
                    BranchHint::None,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> {
                    negated: false,
                    result_value: config.to.base.can_be_i31(),
                    _of: std::marker::PhantomData,
                },
            );
        }
        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
            object,
            shared_base,
        );
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            result_handler(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
                V::<MaybeObject>::from_v::<Map>(map),
                V::<MaybeObject>::from_v::<Map>(rtt),
            ));
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // This only used for custom descriptors, and only structs can have them.
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check(this, map, early_exit_handler);
            }
            let maybe_match = Self::load_immediate_super_rtt::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(this, map);
            result_handler(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
                V::<MaybeObject>::from_v::<Object>(maybe_match),
                V::<MaybeObject>::from_v::<Map>(rtt),
            ));
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            early_exit_handler(
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                            this,
                        )),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(rtt),
                    ),
                    BranchHint::True,
                ),
                EarlyExitConfig::<StringEscapeAnalysisReducer> {
                    negated: false,
                    result_value: true,
                    _of: std::marker::PhantomData,
                },
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                Self::emit_wasm_object_check(this, map, early_exit_handler);
            }
            let type_info = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_wasm_type_info(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
                map,
            );
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                        this,
                    )),
                    V::<Smi>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                        rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                            this,
                        )),
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    )),
                );
                early_exit_handler(
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(
                                WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this),
                            ),
                            ConstOrV::<Word32, u32>::new(rtt_depth as u32),
                            ConstOrV::<Word32, u32>::from_v(supertypes_length),
                        ),
                        BranchHint::True,
                    ),
                    EarlyExitConfig::<StringEscapeAnalysisReducer> {
                        negated: true,
                        result_value: false,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            let maybe_match =
                V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                    rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(
                        this,
                    )),
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTypeInfo::SUPERTYPES_OFFSET.wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth)),
                ));
            result_handler(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm(this)),
                V::<MaybeObject>::from_v::<Object>(maybe_match),
                V::<MaybeObject>::from_v::<Map>(rtt),
            ));
        }
    }
}

rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as Asm<AssemblerWasmLoweringReducerMachineOptimizationReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerMachineOptimizationReducer = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::asm);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer = WasmLoweringReducer::<StringEscapeAnalysisReducer>::asm);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceGlobalGet: reduce_global_get(this: *mut Self, instance: V<WasmTrustedInstanceData>, global: *const WasmGlobal) -> V<Any> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_global_get);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceGlobalGet: reduce_global_get(this: *mut Self, instance: V<WasmTrustedInstanceData>, global: *const WasmGlobal) -> V<Any> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_global_get);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceGlobalSet: reduce_global_set(this: *mut Self, instance: V<WasmTrustedInstanceData>, value: V<Any>, global: *const WasmGlobal) -> OpIndex = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_global_set);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceGlobalSet: reduce_global_set(this: *mut Self, instance: V<WasmTrustedInstanceData>, value: V<Any>, global: *const WasmGlobal) -> OpIndex = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_global_set);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceRootConstant: reduce_root_constant(this: *mut Self, index: RootIndex) -> OpIndex = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_root_constant);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceRootConstant: reduce_root_constant(this: *mut Self, index: RootIndex) -> OpIndex = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_root_constant);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceIsRootConstant: reduce_is_root_constant(this: *mut Self, object: OpIndex, index: RootIndex) -> V<Word32> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_is_root_constant);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceIsRootConstant: reduce_is_root_constant(this: *mut Self, object: OpIndex, index: RootIndex) -> V<Word32> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_is_root_constant);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceNull: reduce_null(this: *mut Self, type_: ValueType) -> OpIndex = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_null);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceNull: reduce_null(this: *mut Self, type_: ValueType) -> OpIndex = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_null);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceIsNull: reduce_is_null(this: *mut Self, object: OpIndex, type_: ValueType) -> V<Word32> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_is_null);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceIsNull: reduce_is_null(this: *mut Self, object: OpIndex, type_: ValueType) -> V<Word32> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_is_null);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceAssertNotNull: reduce_assert_not_null(this: *mut Self, object: V<Object>, frame_state: OptionalV<EagerFrameState>, type_: ValueType, trap_id: TrapId) -> V<Object> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_assert_not_null);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceAssertNotNull: reduce_assert_not_null(this: *mut Self, object: V<Object>, frame_state: OptionalV<EagerFrameState>, type_: ValueType, trap_id: TrapId) -> V<Object> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_assert_not_null);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceRttCanon: reduce_rtt_canon(this: *mut Self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_rtt_canon);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceRttCanon: reduce_rtt_canon(this: *mut Self, rtts: V<FixedArray>, type_index: ModuleTypeIndex) -> V<Map> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_rtt_canon);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmTypeCheck: reduce_wasm_type_check(this: *mut Self, object: V<Object>, rtt: OptionalV<Map>, config: WasmTypeCheckConfig) -> V<Word32> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_wasm_type_check);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmTypeCheck: reduce_wasm_type_check(this: *mut Self, object: V<Object>, rtt: OptionalV<Map>, config: WasmTypeCheckConfig) -> V<Word32> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_wasm_type_check);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmTypeCast: reduce_wasm_type_cast(this: *mut Self, object: V<Object>, rtt: OptionalV<Map>, frame_state: OptionalV<EagerFrameState>, config: WasmTypeCheckConfig) -> V<Object> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_wasm_type_cast);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmTypeCast: reduce_wasm_type_cast(this: *mut Self, object: V<Object>, rtt: OptionalV<Map>, frame_state: OptionalV<EagerFrameState>, config: WasmTypeCheckConfig) -> V<Object> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_wasm_type_cast);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceAnyConvertExtern: reduce_any_convert_extern(this: *mut Self, object: V<Object>, is_shared: SharedFlag, is_nullable: bool) -> V<Object> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_any_convert_extern);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceAnyConvertExtern: reduce_any_convert_extern(this: *mut Self, object: V<Object>, is_shared: SharedFlag, is_nullable: bool) -> V<Object> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_any_convert_extern);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceExternConvertAny: reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_extern_convert_any);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceExternConvertAny: reduce_extern_convert_any(this: *mut Self, object: V<Object>, is_nullable: bool) -> V<Object> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_extern_convert_any);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmTypeAnnotation: reduce_wasm_type_annotation(this: *mut Self, value: V<Object>, type_: ValueType) -> V<Object> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_wasm_type_annotation);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmTypeAnnotation: reduce_wasm_type_annotation(this: *mut Self, value: V<Object>, type_: ValueType) -> V<Object> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_wasm_type_annotation);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStructGet: reduce_struct_get(this: *mut Self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, frame_state: OptionalV<EagerFrameState>, type_: *const StructType, type_index: ModuleTypeIndex, field_index: i32, is_signed: bool, null_check: CheckForNull, memory_order: optional<u8>) -> V<Any> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_struct_get);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStructGet: reduce_struct_get(this: *mut Self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, frame_state: OptionalV<EagerFrameState>, type_: *const StructType, type_index: ModuleTypeIndex, field_index: i32, is_signed: bool, null_check: CheckForNull, memory_order: optional<u8>) -> V<Any> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_struct_get);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStructSet: reduce_struct_set(this: *mut Self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: V<Any>, frame_state: OptionalV<EagerFrameState>, type_: *const StructType, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: optional<u8>, write_barrier: WriteBarrierKind, kind: StructSetOpKind) -> V<None_> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_struct_set);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStructSet: reduce_struct_set(this: *mut Self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: V<Any>, frame_state: OptionalV<EagerFrameState>, type_: *const StructType, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: optional<u8>, write_barrier: WriteBarrierKind, kind: StructSetOpKind) -> V<None_> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_struct_set);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStructAtomicRmw: reduce_struct_atomic_rmw(this: *mut Self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, type_: *const StructType, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: AtomicMemoryOrder) -> V<Word> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_struct_atomic_rmw);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStructAtomicRmw: reduce_struct_atomic_rmw(this: *mut Self, object: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, type_: *const StructType, type_index: ModuleTypeIndex, field_index: i32, null_check: CheckForNull, memory_order: AtomicMemoryOrder) -> V<Word> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_struct_atomic_rmw);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArrayGet: reduce_array_get(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, array_type: *const ArrayType, is_signed: bool, memory_order: optional<u8>, shared_base: SharedFlag) -> V<Any> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_array_get);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArrayGet: reduce_array_get(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, array_type: *const ArrayType, is_signed: bool, memory_order: optional<u8>, shared_base: SharedFlag) -> V<Any> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_array_get);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArraySet: reduce_array_set(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: V<Any>, element_type: ValueType, is_shared: SharedFlag, memory_order: optional<u8>, write_barrier: WriteBarrierKind, kind: ArraySetOpKind) -> V<None_> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_array_set);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArraySet: reduce_array_set(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: V<Any>, element_type: ValueType, is_shared: SharedFlag, memory_order: optional<u8>, write_barrier: WriteBarrierKind, kind: ArraySetOpKind) -> V<None_> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_array_set);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArrayAtomicRmw: reduce_array_atomic_rmw(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, element_type: ValueType, is_shared: SharedFlag, memory_order: AtomicMemoryOrder) -> OpIndex = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_array_atomic_rmw);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArrayAtomicRmw: reduce_array_atomic_rmw(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, index: V<Word32>, value: OpIndex, expected: OptionalOpIndex, bin_op: AtomicRMWOpBinOp, element_type: ValueType, is_shared: SharedFlag, memory_order: AtomicMemoryOrder) -> OpIndex = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_array_atomic_rmw);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceArrayLength: reduce_array_length(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, frame_state: OptionalV<EagerFrameState>, null_check: CheckForNull, shared_base: SharedFlag) -> V<Word32> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_array_length);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceArrayLength: reduce_array_length(this: *mut Self, array: V<Union<WasmArray, WasmNull>>, frame_state: OptionalV<EagerFrameState>, null_check: CheckForNull, shared_base: SharedFlag) -> V<Word32> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_array_length);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmAllocateArray: reduce_wasm_allocate_array(this: *mut Self, rtt: V<Map>, length: V<Word32>, array_type: *const ArrayType) -> V<WasmArray> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_wasm_allocate_array);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmAllocateArray: reduce_wasm_allocate_array(this: *mut Self, rtt: V<Map>, length: V<Word32>, array_type: *const ArrayType) -> V<WasmArray> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_wasm_allocate_array);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmAllocateStruct: reduce_wasm_allocate_struct(this: *mut Self, rtt: V<Map>, struct_type: *const StructType, type_index: ModuleTypeIndex) -> V<WasmStruct> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_wasm_allocate_struct);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmAllocateStruct: reduce_wasm_allocate_struct(this: *mut Self, rtt: V<Map>, struct_type: *const StructType, type_index: ModuleTypeIndex) -> V<WasmStruct> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_wasm_allocate_struct);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceWasmRefFunc: reduce_wasm_ref_func(this: *mut Self, wasm_instance: V<WasmTrustedInstanceData>, function_index: u32) -> V<WasmFuncRef> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_wasm_ref_func);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceWasmRefFunc: reduce_wasm_ref_func(this: *mut Self, wasm_instance: V<WasmTrustedInstanceData>, function_index: u32) -> V<WasmFuncRef> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_wasm_ref_func);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStringAsWtf16: reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_string_as_wtf16);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStringAsWtf16: reduce_string_as_wtf16(this: *mut Self, string: V<String>) -> V<String> = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_string_as_wtf16);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as ReduceStringPrepareForGetCodeUnit: reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reduce_string_prepare_for_get_code_unit);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as ReduceStringPrepareForGetCodeUnit: reduce_string_prepare_for_get_code_unit(this: *mut Self, original_string: V<Object>) -> OpIndex = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reduce_string_prepare_for_get_code_unit);

pub trait IsNull: Sized {
    unsafe fn is_null(this: *mut Self, input: V<Object>, type_: ValueType) -> V<Word32>;
}

pub trait RejectNonWasmObject: Sized {
    unsafe fn reject_non_wasm_object(this: *mut Self, map: V<Map>, result_label: *mut Label<LabelBase<false, Word32>>);
}

pub trait TrapOnNonWasmObject: Sized {
    unsafe fn trap_on_non_wasm_object(this: *mut Self, map: V<Map>, frame_state: OptionalV<EagerFrameState>);
}

rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as RejectNonWasmObject: reject_non_wasm_object(this: *mut Self, map: V<Map>, result_label: *mut Label<LabelBase<false, Word32>>) = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::reject_non_wasm_object);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as RejectNonWasmObject: reject_non_wasm_object(this: *mut Self, map: V<Map>, result_label: *mut Label<LabelBase<false, Word32>>) = WasmLoweringReducer::<StringEscapeAnalysisReducer>::reject_non_wasm_object);
rt::forward!(WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>> as TrapOnNonWasmObject: trap_on_non_wasm_object(this: *mut Self, map: V<Map>, frame_state: OptionalV<EagerFrameState>) = WasmLoweringReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>::trap_on_non_wasm_object);
rt::forward!(WasmLoweringReducer<StringEscapeAnalysisReducer> as TrapOnNonWasmObject: trap_on_non_wasm_object(this: *mut Self, map: V<Map>, frame_state: OptionalV<EagerFrameState>) = WasmLoweringReducer::<StringEscapeAnalysisReducer>::trap_on_non_wasm_object);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/wasm_lowering_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
