// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operations.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::optional::optional;
use crate::lib::tuple::{
    get_mut_0, get_mut_0_6, get_mut_0_tuple, get_mut_1, get_mut_1_6, get_mut_1_tuple, get_mut_2_2, get_mut_2_4,
    get_mut_2_tuple, get_mut_3_2, get_mut_3_tuple, get_mut_4_2, get_mut_array, get_mut_handle, get_mut_tuple_ref_4,
    get_mut_tuple_ref_5, get_mut_tuple_ref_6,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_5,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::vector_of;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::heap_refs::{NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::turboshaft::copying_phase::{
    AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
    AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
    AssembleOutputGraphToNumberOrNumericClosureStackBottomEmitProjectionReducer,
    AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
    OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    OutputGraphAssemblerStackBottomDeadCodeEliminationReducer, OutputGraphAssemblerStackBottomEmitProjectionReducer,
    OutputGraphAssemblerStackBottomMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::graph::{Graph, allocate_op_storage};
use crate::src::compiler::turboshaft::index::{
    Any, Float64, LazyFrameState, None_, OpIndex, ShadowyOpIndexVectorWrapper, Simd128, V, Word, Word64Pair,
};
use crate::src::compiler::turboshaft::operations::{
    A1, A11F8, AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp,
    ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, B0100,
    B11F8, BigIntBinopOp, BigIntComparisonOp, BigIntUnaryOp, BitcastWord32PairToFloat64Op, C1, CatchBlockBeginOp,
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind, CheckEqualsInternalizedStringOp,
    CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp,
    CompareMapsOp, ComparisonOp, ConstantOp, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOpInputInterpretation, D0, D0100, DeadOp, DebugBreakOp,
    DebugPrintOp, DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp,
    FastApiCallOp, FindOrderedHashEntryOp, FixedArityOperationT, Float64SameValueOp, FloatBinopOp, FloatIsOp,
    FloatUnaryOp, FrameConstantOp, GenericBinopOp, GenericUnopOp, GetContinuationPreservedEmbedderDataOp, GlobalGetOp,
    GlobalSetOp, IsNullOp, IsRootConstantOp, JSStackCheckOp, LaneKind, LoadDataViewElementOp, LoadDictionaryFieldOp,
    LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp,
    LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp,
    MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp,
    NewArrayOp, NewConsStringOp, NullOp, ObjectIsNumericValueOp, ObjectIsOp, OperationT, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedUnaryOp, PauseOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SelectOp, SelectOpImplementation,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp,
    Simd128LoadTransformOp, Simd128LoadTransformOpTransformKind, Simd128MoveLaneOp, Simd128ReduceOp,
    Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp, Simd128TernaryOp,
    Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp,
    Simd256LoadTransformOpTransformKind, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp,
    Simd256TernaryOp, Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp,
    StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
    StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StructAtomicRMWOp, StructGetOp, StructSetOp, TaggedBitcastOp,
    TaggedBitcastOpKind, TailCallOp, ToNumberOrNumericOp, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp,
    WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp,
    WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op, Word64AddSub128BinopOp, Word64MulWideOp,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordUnaryOp,
};
use crate::src::compiler::turboshaft::representations::{FloatRepresentation, RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_4, INLINE_SIZE_8};
use crate::src::copies::lib::tuple::{
    get_mut_abort_reason, get_mut_allocation_type_0, get_mut_allocation_type_1, get_mut_arguments_length_op_kind_0,
    get_mut_arguments_length_op_kind_1, get_mut_bigint_binop_op_kind, get_mut_bigint_comparison_op_kind,
    get_mut_bigint_unary_op_kind, get_mut_bool_0_bool, get_mut_bool_0_deoptimize_parameters, get_mut_bool_1,
    get_mut_comparison_op_kind_0, get_mut_comparison_op_kind_1, get_mut_constant_op_kind_0, get_mut_constant_op_kind_1,
    get_mut_convert_op_kind_0, get_mut_convert_op_kind_1, get_mut_convert_receiver_mode,
    get_mut_create_arguments_type_0, get_mut_create_arguments_type_1, get_mut_double_array_min_max_op_kind,
    get_mut_elements_kind, get_mut_elements_transition, get_mut_elements_transition_with_multiple_sources,
    get_mut_external_pointer_tag_range, get_mut_feedback_source, get_mut_find_ordered_hash_entry_op_kind,
    get_mut_float_binop_op_kind_0, get_mut_float_binop_op_kind_1, get_mut_float_unary_op_kind_0,
    get_mut_float_unary_op_kind_1, get_mut_frame_constant_op_kind, get_mut_generic_binop_op_kind_0,
    get_mut_generic_binop_op_kind_1, get_mut_generic_unop_op_kind_0, get_mut_generic_unop_op_kind_1,
    get_mut_grow_fast_elements_mode_0, get_mut_grow_fast_elements_mode_1, get_mut_i32_0_i32_tuple,
    get_mut_js_primitive_kind_0, get_mut_js_primitive_kind_1, get_mut_js_stack_check_op_kind,
    get_mut_lazy_deopt_on_throw, get_mut_load_op_kind_0, get_mut_load_op_kind_1, get_mut_map_ref_zone_compact_set,
    get_mut_module_type_index, get_mut_new_array_op_kind_0, get_mut_new_array_op_kind_1, get_mut_numeric_kind_0,
    get_mut_numeric_kind_1, get_mut_object_conversion_0, get_mut_object_conversion_1, get_mut_object_is_op_kind_0,
    get_mut_object_is_op_kind_1, get_mut_overflow_checked_binop_op_kind_0, get_mut_overflow_checked_binop_op_kind_1,
    get_mut_overflow_checked_unary_op_kind_0, get_mut_overflow_checked_unary_op_kind_1, get_mut_root_index,
    get_mut_same_value_op_mode, get_mut_shared_flag_0, get_mut_shared_flag_1, get_mut_shift_op_kind_0,
    get_mut_shift_op_kind_1, get_mut_simd128_binop_op_kind, get_mut_simd128_extract_lane_op_kind_0,
    get_mut_simd128_extract_lane_op_kind_1, get_mut_simd128_reduce_op_kind, get_mut_simd128_replace_lane_op_kind_0,
    get_mut_simd128_replace_lane_op_kind_1, get_mut_simd128_shift_op_kind, get_mut_simd128_shuffle_op_kind_0,
    get_mut_simd128_shuffle_op_kind_1, get_mut_simd128_splat_op_kind, get_mut_simd128_ternary_op_kind,
    get_mut_simd128_test_op_kind, get_mut_simd128_unary_op_kind, get_mut_simd256_binop_op_kind,
    get_mut_simd256_shift_op_kind, get_mut_simd256_splat_op_kind, get_mut_simd256_ternary_op_kind,
    get_mut_simd256_unary_op_kind, get_mut_simd256_unpack_op_kind, get_mut_stack_check_kind, get_mut_string_at_op_kind,
    get_mut_string_comparison_op_kind, get_mut_string_to_case_intl_op_kind_0, get_mut_string_to_case_intl_op_kind_1,
    get_mut_struct_type_0, get_mut_struct_type_1, get_mut_untagged_kind_0, get_mut_untagged_kind_0_2,
    get_mut_untagged_kind_1, get_mut_untagged_kind_1_2, get_mut_usize, get_mut_value_type,
    get_mut_word32_pair_binop_op_kind, get_mut_word64_add_sub128_binop_op_kind, get_mut_word64_mul_wide_op_kind,
    get_mut_word_binop_op_kind_0, get_mut_word_binop_op_kind_1, get_mut_word_unary_op_kind_0,
    get_mut_word_unary_op_kind_1,
};
use crate::src::copies::lib::utility::integer_sequence_6;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerDeadCodeEliminationReducer, AssemblerMachineOptimizationReducer,
};

pub const OP_MASK_T_VALUE: usize = 1099511627858;

impl A11F8 {
    pub const VALUE: usize = 1294784892869017682;
}

impl B11F8 {
    pub const VALUE: usize = 1294784897163984978;
}

impl D0 {
    pub const VALUE: usize = 19756849561682;
}

impl A1 {
    pub const VALUE: usize = 281474976710738;
}

impl C1 {
    pub const VALUE: usize = 282574488338514;
}

impl B0100 {
    pub const VALUE: usize = 72057598332895314;
}

impl D0100 {
    pub const VALUE: usize = 72077350887489618;
}

impl OperationT<PhiOp> {
    #[inline]
    pub unsafe fn make_graph_phi_op_word_representation(
        graph: *mut Graph,
        input_count: usize,
        args: ShadowyOpIndexVectorWrapper,
        args_2: WordRepresentation,
    ) -> *mut PhiOp {
        let ptr = allocate_op_storage(graph, Self::storage_slot_count(input_count));
        let result = ptr as *mut PhiOp;
        PhiOp::construct(result, args.to_op_index_vector(), args_2.base);
        // If this DCHECK fails, then the number of inputs specified in the
        // operation constructor and in the static New function disagree.
        result
    }
}

impl FixedArityOperationT<0, ArgumentsLengthOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_arguments_length_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = ArgumentsLengthOp::options(OperationT::<ArgumentsLengthOp>::derived_this(
            this as *const OperationT<ArgumentsLengthOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_i32(&raw const fn_, *get_mut_arguments_length_op_kind_0(&raw mut options), *get_mut_arguments_length_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_arguments_length_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_arguments_length_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<0, CatchBlockBeginOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_catch_block_begin_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> V<Object> {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_catch_block_begin_closure_graph_emitter_emit_projection_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomEmitProjectionReducer,
        mapper: *mut OutputGraphAssemblerStackBottomEmitProjectionReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> V<Object> {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomEmitProjectionReducer::call_stack_bottom_emit_projection_reducer(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_catch_block_begin_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> V<Object> {
        Self::explode_impl_assemble_output_graph_catch_block_begin_closure_graph_emitter_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_catch_block_begin_closure_graph_emitter_emit_projection_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomEmitProjectionReducer,
        mapper: *mut OutputGraphAssemblerStackBottomEmitProjectionReducer,
    ) -> V<Object> {
        Self::explode_impl_assemble_output_graph_catch_block_begin_closure_graph_emitter_emit_projection_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, CommentOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_comment_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            CommentOp::options(OperationT::<CommentOp>::derived_this(this as *const OperationT<CommentOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_str(&raw const fn_, *get_mut_tuple_ref_5::<i8>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_comment_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_comment_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, ConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_constant_op_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            ConstantOp::options(OperationT::<ConstantOp>::derived_this(this as *const OperationT<ConstantOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_constant_op_storage(&raw const fn_, *get_mut_constant_op_kind_0(&raw mut options), *get_mut_constant_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_constant_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_constant_op_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<0, DeadOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_dead_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_2(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_dead_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_dead_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, DebugBreakOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_debug_break_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_3(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_debug_break_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_debug_break_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, FrameConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_frame_constant_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = FrameConstantOp::options(OperationT::<FrameConstantOp>::derived_this(
            this as *const OperationT<FrameConstantOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_frame_constant_op_kind(&raw const fn_, *get_mut_frame_constant_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_frame_constant_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_frame_constant_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, GetContinuationPreservedEmbedderDataOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_get_continuation_preserved_embedder_data_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_4(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_get_continuation_preserved_embedder_data_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_get_continuation_preserved_embedder_data_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, LoadRootRegisterOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_load_root_register_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_5(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_load_root_register_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_load_root_register_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, LoadStackPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_load_stack_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_6(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_load_stack_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_load_stack_pointer_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, MajorGCForCompilerTestingOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_major_gc_for_compiler_testing_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_7(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_major_gc_for_compiler_testing_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_major_gc_for_compiler_testing_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, MemoryBarrierOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_memory_barrier_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = MemoryBarrierOp::options(OperationT::<MemoryBarrierOp>::derived_this(
            this as *const OperationT<MemoryBarrierOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_atomic_memory_order(&raw const fn_, *get_mut_tuple_ref_6(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_memory_barrier_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_memory_barrier_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, NullOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_null_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = NullOp::options(OperationT::<NullOp>::derived_this(this as *const OperationT<NullOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_value_type(&raw const fn_, *get_mut_value_type(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_null_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_null_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, OsrValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_osr_value_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            OsrValueOp::options(OperationT::<OsrValueOp>::derived_this(this as *const OperationT<OsrValueOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_i32(&raw const fn_, *get_mut_i32_0_i32_tuple(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_osr_value_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_osr_value_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, PauseOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_pause_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_8(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_pause_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_pause_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, RootConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_root_constant_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = RootConstantOp::options(OperationT::<RootConstantOp>::derived_this(
            this as *const OperationT<RootConstantOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_root_index(&raw const fn_, *get_mut_root_index(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_root_constant_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_root_constant_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, RuntimeAbortOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_runtime_abort_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = RuntimeAbortOp::options(OperationT::<RuntimeAbortOp>::derived_this(
            this as *const OperationT<RuntimeAbortOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_abort_reason(&raw const fn_, *get_mut_abort_reason(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_runtime_abort_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_runtime_abort_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, Simd128ConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_simd128_constant_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128ConstantOp::options(OperationT::<Simd128ConstantOp>::derived_this(
            this as *const OperationT<Simd128ConstantOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_u8(
            &raw const fn_,
            *get_mut_array::<u8, 16>(&raw mut options),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_simd128_constant_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_simd128_constant_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, Simd256ConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_simd256_constant_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256ConstantOp::options(OperationT::<Simd256ConstantOp>::derived_this(
            this as *const OperationT<Simd256ConstantOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_u8_2(&raw const fn_, *get_mut_array::<u8, 32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_simd256_constant_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_simd256_constant_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, StackSlotOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_stack_slot_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options =
            StackSlotOp::options(OperationT::<StackSlotOp>::derived_this(this as *const OperationT<StackSlotOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_bool_i32(&raw const fn_, *get_mut_0::<i32, i32, bool>(&raw mut options), *get_mut_1::<i32, i32, bool>(&raw mut options), *get_mut_2_2::<i32, i32, bool>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_stack_slot_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_stack_slot_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, UnreachableOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_unreachable_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_9(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_unreachable_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_unreachable_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, WasmFXArgBufferOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_wasm_fx_arg_buffer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_stack_bottom_dead_code_elimination_reducer_10(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_wasm_fx_arg_buffer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_assemble_output_graph_wasm_fx_arg_buffer_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<0, WasmIncCoverageCounterOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_wasm_inc_coverage_counter_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = WasmIncCoverageCounterOp::options(OperationT::<WasmIncCoverageCounterOp>::derived_this(
            this as *const OperationT<WasmIncCoverageCounterOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_usize(&raw const fn_, *get_mut_usize(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_wasm_inc_coverage_counter_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_wasm_inc_coverage_counter_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, WasmStackCheckOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_wasm_stack_check_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = WasmStackCheckOp::options(OperationT::<WasmStackCheckOp>::derived_this(
            this as *const OperationT<WasmStackCheckOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_js_stack_check_op_kind(&raw const fn_, *get_mut_js_stack_check_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_wasm_stack_check_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_wasm_stack_check_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_0<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, AbortCSADcheckOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_abort_csa_dcheck_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<AbortCSADcheckOp>::input_usize_2(this as *const OperationT<AbortCSADcheckOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_abort_csa_dcheck_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_abort_csa_dcheck_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, AllocateOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_allocate_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            AllocateOp::options(OperationT::<AllocateOp>::derived_this(this as *const OperationT<AllocateOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_allocation_alignment(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<AllocateOp>::input_usize_2(this as *const OperationT<AllocateOp>, 0).base), *get_mut_allocation_type_0(&raw mut options), *get_mut_allocation_type_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_allocate_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_allocate_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, AnyConvertExternOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_any_convert_extern_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = AnyConvertExternOp::options(OperationT::<AnyConvertExternOp>::derived_this(
            this as *const OperationT<AnyConvertExternOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_bool_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<AnyConvertExternOp>::input_usize_2(this as *const OperationT<AnyConvertExternOp>, 0).base), *get_mut_shared_flag_0(&raw mut options), *get_mut_shared_flag_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_any_convert_extern_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_any_convert_extern_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, AssumeMapOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_assume_map_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            AssumeMapOp::options(OperationT::<AssumeMapOp>::derived_this(this as *const OperationT<AssumeMapOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_map_ref(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<AssumeMapOp>::input_usize_2(this as *const OperationT<AssumeMapOp>, 0).base), *get_mut_map_ref_zone_compact_set(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_assume_map_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_assume_map_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, BigIntUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_bigint_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            BigIntUnaryOp::options(OperationT::<BigIntUnaryOp>::derived_this(this as *const OperationT<BigIntUnaryOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_bigint_unary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BigIntUnaryOp>::input_usize_2(this as *const OperationT<BigIntUnaryOp>, 0).base), *get_mut_bigint_unary_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_bigint_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_bigint_unary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, ChangeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_change_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = ChangeOp::options(OperationT::<ChangeOp>::derived_this(this as *const OperationT<ChangeOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_register_representation(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ChangeOp>::input_usize_2(this as *const OperationT<ChangeOp>, 0).base), *get_mut_0_tuple::<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>(&raw mut options), *get_mut_1_tuple::<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>(&raw mut options), *get_mut_2_tuple::<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>(&raw mut options), *get_mut_3_tuple::<ChangeOpKind, ChangeOpAssumption, RegisterRepresentation, RegisterRepresentation>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_change_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_change_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<1, CheckMaglevTypeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_check_maglev_type_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = CheckMaglevTypeOp::options(OperationT::<CheckMaglevTypeOp>::derived_this(
            this as *const OperationT<CheckMaglevTypeOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_node_type(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckMaglevTypeOp>::input_usize_2(this as *const OperationT<CheckMaglevTypeOp>, 0).base), *get_mut_tuple_ref_4(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_check_maglev_type_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_check_maglev_type_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, CheckTurboshaftTypeOfOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_check_turboshaft_type_of_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = CheckTurboshaftTypeOfOp::options(OperationT::<CheckTurboshaftTypeOfOp>::derived_this(
            this as *const OperationT<CheckTurboshaftTypeOfOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_bool(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckTurboshaftTypeOfOp>::input_usize_2(this as *const OperationT<CheckTurboshaftTypeOfOp>, 0).base), *get_mut_0::<RegisterRepresentation, Type, bool>(&raw mut options), *get_mut_1::<RegisterRepresentation, Type, bool>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, Type, bool>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_check_turboshaft_type_of_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_check_turboshaft_type_of_closure_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, ConvertJSPrimitiveToUntaggedOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_convert_js_primitive_to_untagged_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            ConvertJSPrimitiveToUntaggedOp::options(OperationT::<ConvertJSPrimitiveToUntaggedOp>::derived_this(
                this as *const OperationT<ConvertJSPrimitiveToUntaggedOp>,
            ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_input_assumptions_untagged_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertJSPrimitiveToUntaggedOp>::input_usize_2(this as *const OperationT<ConvertJSPrimitiveToUntaggedOp>, 0).base), *get_mut_untagged_kind_0(&raw mut options), *get_mut_untagged_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_convert_js_primitive_to_untagged_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_convert_js_primitive_to_untagged_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ConvertOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_convert_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            ConvertOp::options(OperationT::<ConvertOp>::derived_this(this as *const OperationT<ConvertOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_convert_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertOp>::input_usize_2(this as *const OperationT<ConvertOp>, 0).base), *get_mut_convert_op_kind_0(&raw mut options), *get_mut_convert_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_convert_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_convert_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_convert_untagged_to_js_primitive_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options =
            ConvertUntaggedToJSPrimitiveOp::options(OperationT::<ConvertUntaggedToJSPrimitiveOp>::derived_this(
                this as *const OperationT<ConvertUntaggedToJSPrimitiveOp>,
            ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_input_interpretation_js_primitive_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertUntaggedToJSPrimitiveOp>::input_usize_2(this as *const OperationT<ConvertUntaggedToJSPrimitiveOp>, 0).base), *get_mut_0_tuple::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>(&raw mut options), *get_mut_1_tuple::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>(&raw mut options), *get_mut_2_tuple::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>(&raw mut options), *get_mut_3_tuple::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, RegisterRepresentation, ConvertUntaggedToJSPrimitiveOpInputInterpretation, CheckForMinusZeroMode>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_convert_untagged_to_js_primitive_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_convert_untagged_to_js_primitive_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<1, DeoptimizeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_deoptimize_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            DeoptimizeOp::options(OperationT::<DeoptimizeOp>::derived_this(this as *const OperationT<DeoptimizeOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_deoptimize_parameters(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<DeoptimizeOp>::input_usize_2(this as *const OperationT<DeoptimizeOp>, 0).base), *get_mut_tuple_ref_5::<DeoptimizeParameters>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_deoptimize_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_deoptimize_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, DoubleArrayMinMaxOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_double_array_min_max_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = DoubleArrayMinMaxOp::options(OperationT::<DoubleArrayMinMaxOp>::derived_this(
            this as *const OperationT<DoubleArrayMinMaxOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_double_array_min_max_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<DoubleArrayMinMaxOp>::input_usize_2(this as *const OperationT<DoubleArrayMinMaxOp>, 0).base), *get_mut_double_array_min_max_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_double_array_min_max_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_double_array_min_max_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, ExternConvertAnyOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_extern_convert_any_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = ExternConvertAnyOp::options(OperationT::<ExternConvertAnyOp>::derived_this(
            this as *const OperationT<ExternConvertAnyOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_bool(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ExternConvertAnyOp>::input_usize_2(this as *const OperationT<ExternConvertAnyOp>, 0).base), *get_mut_bool_0_bool(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_extern_convert_any_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_extern_convert_any_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, FloatIsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_float_is_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            FloatIsOp::options(OperationT::<FloatIsOp>::derived_this(this as *const OperationT<FloatIsOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_float_representation_numeric_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<FloatIsOp>::input_usize_2(this as *const OperationT<FloatIsOp>, 0).base), *get_mut_numeric_kind_0(&raw mut options), *get_mut_numeric_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_float_is_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_float_is_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, FloatUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_float_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            FloatUnaryOp::options(OperationT::<FloatUnaryOp>::derived_this(this as *const OperationT<FloatUnaryOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_float_representation_float_unary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<FloatUnaryOp>::input_usize_2(this as *const OperationT<FloatUnaryOp>, 0).base), *get_mut_float_unary_op_kind_0(&raw mut options), *get_mut_float_unary_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_float_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_float_unary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, GlobalGetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_global_get_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            GlobalGetOp::options(OperationT::<GlobalGetOp>::derived_this(this as *const OperationT<GlobalGetOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_wasm_global(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GlobalGetOp>::input_usize_2(this as *const OperationT<GlobalGetOp>, 0).base), *get_mut_tuple_ref_5::<WasmGlobal>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_global_get_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_global_get_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, IsNullOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_is_null_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = IsNullOp::options(OperationT::<IsNullOp>::derived_this(this as *const OperationT<IsNullOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_value_type(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<IsNullOp>::input_usize_2(this as *const OperationT<IsNullOp>, 0).base), *get_mut_value_type(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_is_null_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_is_null_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, IsRootConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_is_root_constant_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = IsRootConstantOp::options(OperationT::<IsRootConstantOp>::derived_this(
            this as *const OperationT<IsRootConstantOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_root_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<IsRootConstantOp>::input_usize_2(this as *const OperationT<IsRootConstantOp>, 0).base), *get_mut_root_index(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_is_root_constant_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_is_root_constant_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, LoadExternalPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_load_external_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = LoadExternalPointerOp::options(OperationT::<LoadExternalPointerOp>::derived_this(
            this as *const OperationT<LoadExternalPointerOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_external_pointer_tag_range(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadExternalPointerOp>::input_usize_2(this as *const OperationT<LoadExternalPointerOp>, 0).base), *get_mut_external_pointer_tag_range(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_load_external_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_load_external_pointer_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, LoadMessageOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_load_message_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadMessageOp>::input_usize_2(this as *const OperationT<LoadMessageOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_load_message_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_load_message_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, NewArgumentsElementsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_new_arguments_elements_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = NewArgumentsElementsOp::options(OperationT::<NewArgumentsElementsOp>::derived_this(
            this as *const OperationT<NewArgumentsElementsOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_i32(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<NewArgumentsElementsOp>::input_usize_2(this as *const OperationT<NewArgumentsElementsOp>, 0).base), *get_mut_create_arguments_type_0(&raw mut options), *get_mut_create_arguments_type_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_new_arguments_elements_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_new_arguments_elements_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, NewArrayOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_new_array_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            NewArrayOp::options(OperationT::<NewArrayOp>::derived_this(this as *const OperationT<NewArrayOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_allocation_type(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<NewArrayOp>::input_usize_2(this as *const OperationT<NewArrayOp>, 0).base), *get_mut_new_array_op_kind_0(&raw mut options), *get_mut_new_array_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_new_array_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_new_array_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ObjectIsNumericValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_object_is_numeric_value_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = ObjectIsNumericValueOp::options(OperationT::<ObjectIsNumericValueOp>::derived_this(
            this as *const OperationT<ObjectIsNumericValueOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_float_representation_numeric_kind_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ObjectIsNumericValueOp>::input_usize_2(this as *const OperationT<ObjectIsNumericValueOp>, 0).base), *get_mut_numeric_kind_0(&raw mut options), *get_mut_numeric_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_object_is_numeric_value_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_object_is_numeric_value_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ObjectIsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_object_is_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            ObjectIsOp::options(OperationT::<ObjectIsOp>::derived_this(this as *const OperationT<ObjectIsOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_input_assumptions_object_is_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ObjectIsOp>::input_usize_2(this as *const OperationT<ObjectIsOp>, 0).base), *get_mut_object_is_op_kind_0(&raw mut options), *get_mut_object_is_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_object_is_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_object_is_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, OverflowCheckedUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_overflow_checked_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = OverflowCheckedUnaryOp::options(OperationT::<OverflowCheckedUnaryOp>::derived_this(
            this as *const OperationT<OverflowCheckedUnaryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_word_representation_overflow_checked_unary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<OverflowCheckedUnaryOp>::input_usize_2(this as *const OperationT<OverflowCheckedUnaryOp>, 0).base), *get_mut_overflow_checked_unary_op_kind_0(&raw mut options), *get_mut_overflow_checked_unary_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_overflow_checked_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_overflow_checked_unary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, PrepareForLoopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_prepare_for_loop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = PrepareForLoopOp::options(OperationT::<PrepareForLoopOp>::derived_this(
            this as *const OperationT<PrepareForLoopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_feedback_source(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<PrepareForLoopOp>::input_usize_2(this as *const OperationT<PrepareForLoopOp>, 0).base), *get_mut_feedback_source(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_prepare_for_loop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_prepare_for_loop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, RetainOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_retain_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_3(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<RetainOp>::input_usize_2(this as *const OperationT<RetainOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_retain_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_retain_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, RttCanonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_rtt_canon_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            RttCanonOp::options(OperationT::<RttCanonOp>::derived_this(this as *const OperationT<RttCanonOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_module_type_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<RttCanonOp>::input_usize_2(this as *const OperationT<RttCanonOp>, 0).base), *get_mut_module_type_index(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_rtt_canon_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_rtt_canon_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, SetContinuationPreservedEmbedderDataOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_set_continuation_preserved_embedder_data_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_4(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SetContinuationPreservedEmbedderDataOp>::input_usize_2(this as *const OperationT<SetContinuationPreservedEmbedderDataOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_set_continuation_preserved_embedder_data_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_set_continuation_preserved_embedder_data_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, SetStackPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_set_stack_pointer_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_5(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SetStackPointerOp>::input_usize_2(this as *const OperationT<SetStackPointerOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_set_stack_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_set_stack_pointer_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, Simd128ExtractLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_extract_lane_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = Simd128ExtractLaneOp::options(OperationT::<Simd128ExtractLaneOp>::derived_this(
            this as *const OperationT<Simd128ExtractLaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_u8_simd128_extract_lane_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ExtractLaneOp>::input_usize_2(this as *const OperationT<Simd128ExtractLaneOp>, 0).base), *get_mut_simd128_extract_lane_op_kind_0(&raw mut options), *get_mut_simd128_extract_lane_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_extract_lane_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd128_extract_lane_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, Simd128ReduceOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_reduce_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128ReduceOp::options(OperationT::<Simd128ReduceOp>::derived_this(
            this as *const OperationT<Simd128ReduceOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_reduce_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ReduceOp>::input_usize_2(this as *const OperationT<Simd128ReduceOp>, 0).base), *get_mut_simd128_reduce_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_reduce_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd128_reduce_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd128SplatOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_splat_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128SplatOp::options(OperationT::<Simd128SplatOp>::derived_this(
            this as *const OperationT<Simd128SplatOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_splat_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128SplatOp>::input_usize_2(this as *const OperationT<Simd128SplatOp>, 0).base), *get_mut_simd128_splat_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_splat_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd128_splat_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd128TestOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_test_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            Simd128TestOp::options(OperationT::<Simd128TestOp>::derived_this(this as *const OperationT<Simd128TestOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_test_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128TestOp>::input_usize_2(this as *const OperationT<Simd128TestOp>, 0).base), *get_mut_simd128_test_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_test_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd128_test_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd128UnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128UnaryOp::options(OperationT::<Simd128UnaryOp>::derived_this(
            this as *const OperationT<Simd128UnaryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_unary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128UnaryOp>::input_usize_2(this as *const OperationT<Simd128UnaryOp>, 0).base), *get_mut_simd128_unary_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd128_unary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256Extract128LaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> V<Simd128> {
        let mut options = Simd256Extract128LaneOp::options(OperationT::<Simd256Extract128LaneOp>::derived_this(
            this as *const OperationT<Simd256Extract128LaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer::call_with_2_args_graph_emitter_machine_optimization_reducer_u8(&raw const fn_, OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(mapper, OperationT::<Simd256Extract128LaneOp>::input_usize_2(this as *const OperationT<Simd256Extract128LaneOp>, 0).base), *get_mut_tuple_ref_6(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256Extract128LaneOp::options(OperationT::<Simd256Extract128LaneOp>::derived_this(
            this as *const OperationT<Simd256Extract128LaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_u8(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256Extract128LaneOp>::input_usize_2(this as *const OperationT<Simd256Extract128LaneOp>, 0).base), *get_mut_tuple_ref_6(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> V<Simd128> {
        let mut options = Simd256Extract128LaneOp::options(OperationT::<Simd256Extract128LaneOp>::derived_this(
            this as *const OperationT<Simd256Extract128LaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_2_args_stack_bottom_machine_optimization_reducer_u8(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<Simd256Extract128LaneOp>::input_usize_2(this as *const OperationT<Simd256Extract128LaneOp>, 0).base), *get_mut_tuple_ref_6(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_extract128_lane_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    ) -> V<Simd128> {
        Self::explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_reducer_base(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter_dead_code_elimination_reducer(this, fn_, mapper, rt::zeroed!(integer_sequence_1), rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<Simd128> {
        Self::explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter_machine_optimization_reducer(this, fn_, mapper, rt::zeroed!(integer_sequence_1), rt::zeroed!(integer_sequence_1))
    }
}

impl FixedArityOperationT<1, Simd256ShufdOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_shufd_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256ShufdOp::options(OperationT::<Simd256ShufdOp>::derived_this(
            this as *const OperationT<Simd256ShufdOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_u8_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256ShufdOp>::input_usize_2(this as *const OperationT<Simd256ShufdOp>, 0).base), *get_mut_tuple_ref_6(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_shufd_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd256_shufd_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256SplatOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_splat_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256SplatOp::options(OperationT::<Simd256SplatOp>::derived_this(
            this as *const OperationT<Simd256SplatOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd256_splat_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256SplatOp>::input_usize_2(this as *const OperationT<Simd256SplatOp>, 0).base), *get_mut_simd256_splat_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_splat_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd256_splat_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256UnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256UnaryOp::options(OperationT::<Simd256UnaryOp>::derived_this(
            this as *const OperationT<Simd256UnaryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd256_unary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256UnaryOp>::input_usize_2(this as *const OperationT<Simd256UnaryOp>, 0).base), *get_mut_simd256_unary_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_unary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_simd256_unary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, StackPointerGreaterThanOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_stack_pointer_greater_than_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = StackPointerGreaterThanOp::options(OperationT::<StackPointerGreaterThanOp>::derived_this(
            this as *const OperationT<StackPointerGreaterThanOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_stack_check_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StackPointerGreaterThanOp>::input_usize_2(this as *const OperationT<StackPointerGreaterThanOp>, 0).base), *get_mut_stack_check_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_stack_pointer_greater_than_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_stack_pointer_greater_than_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, StaticAssertOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_static_assert_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> V<None_> {
        let mut options = StaticAssertOp::options(OperationT::<StaticAssertOp>::derived_this(
            this as *const OperationT<StaticAssertOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer::call_with_2_args_graph_emitter_machine_optimization_reducer_str(&raw const fn_, OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(mapper, OperationT::<StaticAssertOp>::input_usize_2(this as *const OperationT<StaticAssertOp>, 0).base), *get_mut_tuple_ref_5::<i8>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_static_assert_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = StaticAssertOp::options(OperationT::<StaticAssertOp>::derived_this(
            this as *const OperationT<StaticAssertOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_str(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StaticAssertOp>::input_usize_2(this as *const OperationT<StaticAssertOp>, 0).base), *get_mut_tuple_ref_5::<i8>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_static_assert_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> V<None_> {
        let mut options = StaticAssertOp::options(OperationT::<StaticAssertOp>::derived_this(
            this as *const OperationT<StaticAssertOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_2_args_stack_bottom_machine_optimization_reducer_str(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<StaticAssertOp>::input_usize_2(this as *const OperationT<StaticAssertOp>, 0).base), *get_mut_tuple_ref_5::<i8>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_static_assert_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    ) -> V<None_> {
        Self::explode_impl_1_assemble_output_graph_static_assert_closure_reducer_base(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_static_assert_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_static_assert_closure_graph_emitter_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_static_assert_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<None_> {
        Self::explode_impl_1_assemble_output_graph_static_assert_closure_graph_emitter_machine_optimization_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, StringAsWtf16Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_as_wtf16_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_6(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringAsWtf16Op>::input_usize_2(this as *const OperationT<StringAsWtf16Op>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_string_as_wtf16_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_as_wtf16_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, StringLengthOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_length_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_7(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLengthOp>::input_usize_2(this as *const OperationT<StringLengthOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_string_length_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_length_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, StringPrepareForGetCodeUnitOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_prepare_for_get_code_unit_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_8(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringPrepareForGetCodeUnitOp>::input_usize_2(this as *const OperationT<StringPrepareForGetCodeUnitOp>, 0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_string_prepare_for_get_code_unit_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_prepare_for_get_code_unit_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<1, TaggedBitcastOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_tagged_bitcast_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> V<Any> {
        let mut options = TaggedBitcastOp::options(OperationT::<TaggedBitcastOp>::derived_this(
            this as *const OperationT<TaggedBitcastOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer::call_with_4_args_stack_bottom_machine_optimization_reducer(&raw const fn_, OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(mapper, OperationT::<TaggedBitcastOp>::input_usize_2(this as *const OperationT<TaggedBitcastOp>, 0).base), *get_mut_0::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_1::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = TaggedBitcastOp::options(OperationT::<TaggedBitcastOp>::derived_this(
            this as *const OperationT<TaggedBitcastOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_tagged_bitcast_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TaggedBitcastOp>::input_usize_2(this as *const OperationT<TaggedBitcastOp>, 0).base), *get_mut_0::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_1::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> V<Any> {
        let mut options = TaggedBitcastOp::options(OperationT::<TaggedBitcastOp>::derived_this(
            this as *const OperationT<TaggedBitcastOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_4_args_assembler_machine_optimization_reducer_register_representation(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<TaggedBitcastOp>::input_usize_2(this as *const OperationT<TaggedBitcastOp>, 0).base), *get_mut_0::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_1::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_tagged_bitcast_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    ) -> V<Any> {
        Self::explode_impl_1_assemble_output_graph_tagged_bitcast_closure_reducer_base(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<Any> {
        Self::explode_impl_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter_machine_optimization_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, TransitionElementsKindOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_transition_elements_kind_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = TransitionElementsKindOp::options(OperationT::<TransitionElementsKindOp>::derived_this(
            this as *const OperationT<TransitionElementsKindOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_elements_transition(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionElementsKindOp>::input_usize_2(this as *const OperationT<TransitionElementsKindOp>, 0).base), *get_mut_elements_transition(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_transition_elements_kind_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_transition_elements_kind_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, TruncateJSPrimitiveToUntaggedOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_truncate_js_primitive_to_untagged_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            TruncateJSPrimitiveToUntaggedOp::options(OperationT::<TruncateJSPrimitiveToUntaggedOp>::derived_this(
                this as *const OperationT<TruncateJSPrimitiveToUntaggedOp>,
            ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_input_assumptions_untagged_kind_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TruncateJSPrimitiveToUntaggedOp>::input_usize_2(this as *const OperationT<TruncateJSPrimitiveToUntaggedOp>, 0).base), *get_mut_untagged_kind_0_2(&raw mut options), *get_mut_untagged_kind_1_2(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_truncate_js_primitive_to_untagged_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_truncate_js_primitive_to_untagged_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, TryChangeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_try_change_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options =
            TryChangeOp::options(OperationT::<TryChangeOp>::derived_this(this as *const OperationT<TryChangeOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_float_representation(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TryChangeOp>::input_usize_2(this as *const OperationT<TryChangeOp>, 0).base), *get_mut_0::<TryChangeOpKind, FloatRepresentation, WordRepresentation>(&raw mut options), *get_mut_1::<TryChangeOpKind, FloatRepresentation, WordRepresentation>(&raw mut options), *get_mut_2_2::<TryChangeOpKind, FloatRepresentation, WordRepresentation>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_try_change_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_try_change_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, TypedArrayLengthOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_typed_array_length_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = TypedArrayLengthOp::options(OperationT::<TypedArrayLengthOp>::derived_this(
            this as *const OperationT<TypedArrayLengthOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_elements_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TypedArrayLengthOp>::input_usize_2(this as *const OperationT<TypedArrayLengthOp>, 0).base), *get_mut_elements_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_typed_array_length_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_typed_array_length_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, WasmAllocateStructOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_wasm_allocate_struct_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = WasmAllocateStructOp::options(OperationT::<WasmAllocateStructOp>::derived_this(
            this as *const OperationT<WasmAllocateStructOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_module_type_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WasmAllocateStructOp>::input_usize_2(this as *const OperationT<WasmAllocateStructOp>, 0).base), *get_mut_struct_type_0(&raw mut options), *get_mut_struct_type_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_wasm_allocate_struct_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_wasm_allocate_struct_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, WasmRefFuncOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_wasm_ref_func_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            WasmRefFuncOp::options(OperationT::<WasmRefFuncOp>::derived_this(this as *const OperationT<WasmRefFuncOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_u32(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WasmRefFuncOp>::input_usize_2(this as *const OperationT<WasmRefFuncOp>, 0).base), *get_mut_tuple_ref_4(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_wasm_ref_func_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_wasm_ref_func_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, WasmTypeAnnotationOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_wasm_type_annotation_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = WasmTypeAnnotationOp::options(OperationT::<WasmTypeAnnotationOp>::derived_this(
            this as *const OperationT<WasmTypeAnnotationOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_value_type_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WasmTypeAnnotationOp>::input_usize_2(this as *const OperationT<WasmTypeAnnotationOp>, 0).base), *get_mut_value_type(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_wasm_type_annotation_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_wasm_type_annotation_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, WordUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_word_unary_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> V<Word> {
        let mut options =
            WordUnaryOp::options(OperationT::<WordUnaryOp>::derived_this(this as *const OperationT<WordUnaryOp>));
        AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer::call_with_3_args_stack_bottom(
            &raw const fn_,
            OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(
                mapper,
                OperationT::<WordUnaryOp>::input_usize_2(this as *const OperationT<WordUnaryOp>, 0).base,
            ),
            *get_mut_word_unary_op_kind_0(&raw mut options),
            *get_mut_word_unary_op_kind_1(&raw mut options),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_word_unary_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            WordUnaryOp::options(OperationT::<WordUnaryOp>::derived_this(this as *const OperationT<WordUnaryOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_word_representation_word_unary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WordUnaryOp>::input_usize_2(this as *const OperationT<WordUnaryOp>, 0).base), *get_mut_word_unary_op_kind_0(&raw mut options), *get_mut_word_unary_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_word_unary_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> V<Word> {
        let mut options =
            WordUnaryOp::options(OperationT::<WordUnaryOp>::derived_this(this as *const OperationT<WordUnaryOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_3_args_assembler_machine_optimization_reducer(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<WordUnaryOp>::input_usize_2(this as *const OperationT<WordUnaryOp>, 0).base), *get_mut_word_unary_op_kind_0(&raw mut options), *get_mut_word_unary_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_word_unary_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    ) -> V<Word> {
        Self::explode_impl_1_assemble_output_graph_word_unary_closure_reducer_base(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_word_unary_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_1_assemble_output_graph_word_unary_closure_graph_emitter_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_word_unary_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<Word> {
        Self::explode_impl_1_assemble_output_graph_word_unary_closure_graph_emitter_machine_optimization_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, ArrayGetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_array_get_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options =
            ArrayGetOp::options(OperationT::<ArrayGetOp>::derived_this(this as *const OperationT<ArrayGetOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_atomic_memory_order(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ArrayGetOp>::input(this as *const OperationT<ArrayGetOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ArrayGetOp>::input(this as *const OperationT<ArrayGetOp>, 1).base), *get_mut_0_tuple::<*const ArrayType, bool, optional<u8>, SharedFlag>(&raw mut options), *get_mut_1_tuple::<*const ArrayType, bool, optional<u8>, SharedFlag>(&raw mut options), *get_mut_2_tuple::<*const ArrayType, bool, optional<u8>, SharedFlag>(&raw mut options), *get_mut_3_tuple::<*const ArrayType, bool, optional<u8>, SharedFlag>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_array_get_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_array_get_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<2, BigIntComparisonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_bigint_comparison_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = BigIntComparisonOp::options(OperationT::<BigIntComparisonOp>::derived_this(
            this as *const OperationT<BigIntComparisonOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_bigint_comparison_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BigIntComparisonOp>::input(this as *const OperationT<BigIntComparisonOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BigIntComparisonOp>::input(this as *const OperationT<BigIntComparisonOp>, 1).base), *get_mut_bigint_comparison_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bigint_comparison_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_bigint_comparison_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, BitcastWord32PairToFloat64Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_bitcast_word32_pair_to_float64_op_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> V<Float64> {
        AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer::call_with_2_args_graph_emitter_machine_optimization_reducer_op_index(&raw const fn_, OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(mapper, OperationT::<BitcastWord32PairToFloat64Op>::input(this as *const OperationT<BitcastWord32PairToFloat64Op>, 0).base), OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(mapper, OperationT::<BitcastWord32PairToFloat64Op>::input(this as *const OperationT<BitcastWord32PairToFloat64Op>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BitcastWord32PairToFloat64Op>::input(this as *const OperationT<BitcastWord32PairToFloat64Op>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BitcastWord32PairToFloat64Op>::input(this as *const OperationT<BitcastWord32PairToFloat64Op>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> V<Float64> {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_2_args_stack_bottom_machine_optimization_reducer_op_index(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<BitcastWord32PairToFloat64Op>::input(this as *const OperationT<BitcastWord32PairToFloat64Op>, 0).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<BitcastWord32PairToFloat64Op>::input(this as *const OperationT<BitcastWord32PairToFloat64Op>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bitcast_word32_pair_to_float64_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    ) -> V<Float64> {
        Self::explode_impl_bitcast_word32_pair_to_float64_op_reducer_base(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bitcast_word32_pair_to_float64_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bitcast_word32_pair_to_float64_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<Float64> {
        Self::explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_machine_optimization_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, ChangeOrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_change_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = ChangeOrDeoptOp::options(OperationT::<ChangeOrDeoptOp>::derived_this(
            this as *const OperationT<ChangeOrDeoptOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_check_for_minus_zero_mode(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ChangeOrDeoptOp>::input(this as *const OperationT<ChangeOrDeoptOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ChangeOrDeoptOp>::input(this as *const OperationT<ChangeOrDeoptOp>, 1).base), *get_mut_0::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options), *get_mut_1::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options), *get_mut_2_2::<ChangeOrDeoptOpKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_change_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_change_or_deopt_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, CheckHomomorphicOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_check_homomorphic_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = CheckHomomorphicOp::options(OperationT::<CheckHomomorphicOp>::derived_this(
            this as *const OperationT<CheckHomomorphicOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_7_args_assembler_bool(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckHomomorphicOp>::input(this as *const OperationT<CheckHomomorphicOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckHomomorphicOp>::input(this as *const OperationT<CheckHomomorphicOp>, 1).base), *get_mut_0_6::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(&raw mut options), *get_mut_1_6::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(&raw mut options), *get_mut_2_4::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(&raw mut options), *get_mut_3_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(&raw mut options), *get_mut_4_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, bool, FeedbackSource>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_check_homomorphic_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_check_homomorphic_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<2, CheckedClosureOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_checked_closure_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = CheckedClosureOp::options(OperationT::<CheckedClosureOp>::derived_this(
            this as *const OperationT<CheckedClosureOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_feedback_cell(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckedClosureOp>::input(this as *const OperationT<CheckedClosureOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckedClosureOp>::input(this as *const OperationT<CheckedClosureOp>, 1).base), *get_mut_handle::<FeedbackCell>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_checked_closure_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_checked_closure_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, ComparisonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_comparison_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            ComparisonOp::options(OperationT::<ComparisonOp>::derived_this(this as *const OperationT<ComparisonOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_register_representation(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ComparisonOp>::input(this as *const OperationT<ComparisonOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ComparisonOp>::input(this as *const OperationT<ComparisonOp>, 1).base), *get_mut_comparison_op_kind_0(&raw mut options), *get_mut_comparison_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_comparison_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_comparison_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, ConvertJSPrimitiveToUntaggedOrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = ConvertJSPrimitiveToUntaggedOrDeoptOp::options(OperationT::<
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
        >::derived_this(
            this as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_check_for_minus_zero_mode(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::input(this as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::input(this as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>, 1).base), *get_mut_0_tuple::<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options), *get_mut_1_tuple::<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options), *get_mut_2_tuple::<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options), *get_mut_3_tuple::<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, CheckForMinusZeroMode, FeedbackSource>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_convert_word_to_smi_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = ConvertWordToSmiOrDeoptOp::options(OperationT::<ConvertWordToSmiOrDeoptOp>::derived_this(
            this as *const OperationT<ConvertWordToSmiOrDeoptOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_input_interpretation_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertWordToSmiOrDeoptOp>::input(this as *const OperationT<ConvertWordToSmiOrDeoptOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertWordToSmiOrDeoptOp>::input(this as *const OperationT<ConvertWordToSmiOrDeoptOp>, 1).base), *get_mut_0::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(&raw mut options), *get_mut_1::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, ConvertWordToSmiOrDeoptOpInputInterpretation, FeedbackSource>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_convert_word_to_smi_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_convert_word_to_smi_or_deopt_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, DeoptimizeIfOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_deoptimize_if_closure_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = DeoptimizeIfOp::options(OperationT::<DeoptimizeIfOp>::derived_this(
            this as *const OperationT<DeoptimizeIfOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_deoptimize_parameters(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<DeoptimizeIfOp>::input(this as *const OperationT<DeoptimizeIfOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<DeoptimizeIfOp>::input(this as *const OperationT<DeoptimizeIfOp>, 1).base), *get_mut_bool_0_deoptimize_parameters(&raw mut options), *get_mut_bool_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_deoptimize_if_closure_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> V<None_> {
        let mut options = DeoptimizeIfOp::options(OperationT::<DeoptimizeIfOp>::derived_this(
            this as *const OperationT<DeoptimizeIfOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_4_args_assembler_machine_optimization_reducer_op_index(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<DeoptimizeIfOp>::input(this as *const OperationT<DeoptimizeIfOp>, 0).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<DeoptimizeIfOp>::input(this as *const OperationT<DeoptimizeIfOp>, 1).base), *get_mut_bool_0_deoptimize_parameters(&raw mut options), *get_mut_bool_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_deoptimize_if_closure_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_deoptimize_if_closure_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_deoptimize_if_closure_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<None_> {
        Self::explode_impl_2_assemble_output_graph_deoptimize_if_closure_machine_optimization_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, EnsureWritableFastElementsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_ensure_writable_fast_elements_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<EnsureWritableFastElementsOp>::input(this as *const OperationT<EnsureWritableFastElementsOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<EnsureWritableFastElementsOp>::input(this as *const OperationT<EnsureWritableFastElementsOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_ensure_writable_fast_elements_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_ensure_writable_fast_elements_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, FindOrderedHashEntryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_find_ordered_hash_entry_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = FindOrderedHashEntryOp::options(OperationT::<FindOrderedHashEntryOp>::derived_this(
            this as *const OperationT<FindOrderedHashEntryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_find_ordered_hash_entry_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<FindOrderedHashEntryOp>::input(this as *const OperationT<FindOrderedHashEntryOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<FindOrderedHashEntryOp>::input(this as *const OperationT<FindOrderedHashEntryOp>, 1).base), *get_mut_find_ordered_hash_entry_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_find_ordered_hash_entry_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_find_ordered_hash_entry_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Float64SameValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_float64_same_value_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_3(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Float64SameValueOp>::input(this as *const OperationT<Float64SameValueOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Float64SameValueOp>::input(this as *const OperationT<Float64SameValueOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_float64_same_value_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_float64_same_value_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, FloatBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_float_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            FloatBinopOp::options(OperationT::<FloatBinopOp>::derived_this(this as *const OperationT<FloatBinopOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_float_representation(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<FloatBinopOp>::input(this as *const OperationT<FloatBinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<FloatBinopOp>::input(this as *const OperationT<FloatBinopOp>, 1).base), *get_mut_float_binop_op_kind_0(&raw mut options), *get_mut_float_binop_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_float_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_float_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, GlobalSetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_global_set_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            GlobalSetOp::options(OperationT::<GlobalSetOp>::derived_this(this as *const OperationT<GlobalSetOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_wasm_global(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GlobalSetOp>::input(this as *const OperationT<GlobalSetOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GlobalSetOp>::input(this as *const OperationT<GlobalSetOp>, 1).base), *get_mut_tuple_ref_5::<WasmGlobal>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_global_set_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_global_set_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, LoadFieldByIndexOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_load_field_by_index_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_4(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadFieldByIndexOp>::input(this as *const OperationT<LoadFieldByIndexOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadFieldByIndexOp>::input(this as *const OperationT<LoadFieldByIndexOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_load_field_by_index_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_load_field_by_index_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, LoadStackArgumentOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_load_stack_argument_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_5(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadStackArgumentOp>::input(this as *const OperationT<LoadStackArgumentOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadStackArgumentOp>::input(this as *const OperationT<LoadStackArgumentOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_load_stack_argument_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_load_stack_argument_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, LoadTrustedPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_load_trusted_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = LoadTrustedPointerOp::options(OperationT::<LoadTrustedPointerOp>::derived_this(
            this as *const OperationT<LoadTrustedPointerOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_trusted_pointer_tag_range(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadTrustedPointerOp>::input(this as *const OperationT<LoadTrustedPointerOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadTrustedPointerOp>::input(this as *const OperationT<LoadTrustedPointerOp>, 1).base), *get_mut_0::<LoadOpKind, CppHeapPointerTagRange, i32>(&raw mut options), *get_mut_1::<LoadOpKind, CppHeapPointerTagRange, i32>(&raw mut options), *get_mut_2_2::<LoadOpKind, CppHeapPointerTagRange, i32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_load_trusted_pointer_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_load_trusted_pointer_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, OverflowCheckedBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_overflow_checked_binop_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = OverflowCheckedBinopOp::options(OperationT::<OverflowCheckedBinopOp>::derived_this(
            this as *const OperationT<OverflowCheckedBinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_overflow_checked_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<OverflowCheckedBinopOp>::input(this as *const OperationT<OverflowCheckedBinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<OverflowCheckedBinopOp>::input(this as *const OperationT<OverflowCheckedBinopOp>, 1).base), *get_mut_overflow_checked_binop_op_kind_0(&raw mut options), *get_mut_overflow_checked_binop_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_overflow_checked_binop_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_overflow_checked_binop_closure_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, ProcessWasmArgumentOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_process_wasm_argument_op_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_6(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ProcessWasmArgumentOp>::input(this as *const OperationT<ProcessWasmArgumentOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ProcessWasmArgumentOp>::input(this as *const OperationT<ProcessWasmArgumentOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_process_wasm_argument_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_process_wasm_argument_op_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, SameValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_same_value_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            SameValueOp::options(OperationT::<SameValueOp>::derived_this(this as *const OperationT<SameValueOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_same_value_op_mode(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SameValueOp>::input(this as *const OperationT<SameValueOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SameValueOp>::input(this as *const OperationT<SameValueOp>, 1).base), *get_mut_same_value_op_mode(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_same_value_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_same_value_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, ShiftOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_shift_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = ShiftOp::options(OperationT::<ShiftOp>::derived_this(this as *const OperationT<ShiftOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_shift_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ShiftOp>::input(this as *const OperationT<ShiftOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ShiftOp>::input(this as *const OperationT<ShiftOp>, 1).base), *get_mut_shift_op_kind_0(&raw mut options), *get_mut_shift_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_shift_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_shift_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128BinopOp::options(OperationT::<Simd128BinopOp>::derived_this(
            this as *const OperationT<Simd128BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_simd128_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128BinopOp>::input(this as *const OperationT<Simd128BinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128BinopOp>::input(this as *const OperationT<Simd128BinopOp>, 1).base), *get_mut_simd128_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd128LoadPairDeinterleaveOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_load_pair_deinterleave_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            Simd128LoadPairDeinterleaveOp::options(OperationT::<Simd128LoadPairDeinterleaveOp>::derived_this(
                this as *const OperationT<Simd128LoadPairDeinterleaveOp>,
            ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_simd128_load_pair_deinterleave_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LoadPairDeinterleaveOp>::input(this as *const OperationT<Simd128LoadPairDeinterleaveOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LoadPairDeinterleaveOp>::input(this as *const OperationT<Simd128LoadPairDeinterleaveOp>, 1).base), *get_mut_load_op_kind_0(&raw mut options), *get_mut_load_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_load_pair_deinterleave_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_load_pair_deinterleave_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128LoadTransformOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_load_transform_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = Simd128LoadTransformOp::options(OperationT::<Simd128LoadTransformOp>::derived_this(
            this as *const OperationT<Simd128LoadTransformOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_transform_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LoadTransformOp>::input(this as *const OperationT<Simd128LoadTransformOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LoadTransformOp>::input(this as *const OperationT<Simd128LoadTransformOp>, 1).base), *get_mut_0::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_1::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_2_2::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_load_transform_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_load_transform_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128MoveLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_move_lane_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = Simd128MoveLaneOp::options(OperationT::<Simd128MoveLaneOp>::derived_this(
            this as *const OperationT<Simd128MoveLaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_u8(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128MoveLaneOp>::input(this as *const OperationT<Simd128MoveLaneOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128MoveLaneOp>::input(this as *const OperationT<Simd128MoveLaneOp>, 1).base), *get_mut_0::<Simd128ReplaceLaneOpKind, u8, u8>(&raw mut options), *get_mut_1::<Simd128ReplaceLaneOpKind, u8, u8>(&raw mut options), *get_mut_2_2::<Simd128ReplaceLaneOpKind, u8, u8>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_move_lane_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_move_lane_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128ReplaceLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_replace_lane_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = Simd128ReplaceLaneOp::options(OperationT::<Simd128ReplaceLaneOp>::derived_this(
            this as *const OperationT<Simd128ReplaceLaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_u8(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ReplaceLaneOp>::input(this as *const OperationT<Simd128ReplaceLaneOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ReplaceLaneOp>::input(this as *const OperationT<Simd128ReplaceLaneOp>, 1).base), *get_mut_simd128_replace_lane_op_kind_0(&raw mut options), *get_mut_simd128_replace_lane_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_replace_lane_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_replace_lane_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128ShiftOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_shift_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128ShiftOp::options(OperationT::<Simd128ShiftOp>::derived_this(
            this as *const OperationT<Simd128ShiftOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_simd128_shift_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ShiftOp>::input(this as *const OperationT<Simd128ShiftOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ShiftOp>::input(this as *const OperationT<Simd128ShiftOp>, 1).base), *get_mut_simd128_shift_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_shift_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_shift_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd128ShuffleOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_shuffle_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = Simd128ShuffleOp::options(OperationT::<Simd128ShuffleOp>::derived_this(
            this as *const OperationT<Simd128ShuffleOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_u8_array(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ShuffleOp>::input(this as *const OperationT<Simd128ShuffleOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128ShuffleOp>::input(this as *const OperationT<Simd128ShuffleOp>, 1).base), *get_mut_simd128_shuffle_op_kind_0(&raw mut options), *get_mut_simd128_shuffle_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_shuffle_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd128_shuffle_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd256BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256BinopOp::options(OperationT::<Simd256BinopOp>::derived_this(
            this as *const OperationT<Simd256BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_simd256_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256BinopOp>::input(this as *const OperationT<Simd256BinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256BinopOp>::input(this as *const OperationT<Simd256BinopOp>, 1).base), *get_mut_simd256_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd256_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd256LoadTransformOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_load_transform_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = Simd256LoadTransformOp::options(OperationT::<Simd256LoadTransformOp>::derived_this(
            this as *const OperationT<Simd256LoadTransformOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_transform_kind_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256LoadTransformOp>::input(this as *const OperationT<Simd256LoadTransformOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256LoadTransformOp>::input(this as *const OperationT<Simd256LoadTransformOp>, 1).base), *get_mut_0::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_1::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_2_2::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_load_transform_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd256_load_transform_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd256ShiftOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_shift_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256ShiftOp::options(OperationT::<Simd256ShiftOp>::derived_this(
            this as *const OperationT<Simd256ShiftOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_simd256_shift_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256ShiftOp>::input(this as *const OperationT<Simd256ShiftOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256ShiftOp>::input(this as *const OperationT<Simd256ShiftOp>, 1).base), *get_mut_simd256_shift_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_shift_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd256_shift_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd256ShufpsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_shufps_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256ShufpsOp::options(OperationT::<Simd256ShufpsOp>::derived_this(
            this as *const OperationT<Simd256ShufpsOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_u8_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256ShufpsOp>::input(this as *const OperationT<Simd256ShufpsOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256ShufpsOp>::input(this as *const OperationT<Simd256ShufpsOp>, 1).base), *get_mut_tuple_ref_6(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_shufps_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd256_shufps_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd256UnpackOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_unpack_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256UnpackOp::options(OperationT::<Simd256UnpackOp>::derived_this(
            this as *const OperationT<Simd256UnpackOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_simd256_unpack_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256UnpackOp>::input(this as *const OperationT<Simd256UnpackOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256UnpackOp>::input(this as *const OperationT<Simd256UnpackOp>, 1).base), *get_mut_simd256_unpack_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_unpack_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_simd256_unpack_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, SimdPack128To256Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_simd_pack128_to256_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_7(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SimdPack128To256Op>::input(this as *const OperationT<SimdPack128To256Op>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SimdPack128To256Op>::input(this as *const OperationT<SimdPack128To256Op>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd_pack128_to256_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_simd_pack128_to256_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, StoreMessageOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_store_message_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_8(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreMessageOp>::input(this as *const OperationT<StoreMessageOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreMessageOp>::input(this as *const OperationT<StoreMessageOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_store_message_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_store_message_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, StringAtOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_string_at_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            StringAtOp::options(OperationT::<StringAtOp>::derived_this(this as *const OperationT<StringAtOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_string_at_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringAtOp>::input(this as *const OperationT<StringAtOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringAtOp>::input(this as *const OperationT<StringAtOp>, 1).base), *get_mut_string_at_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_at_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_string_at_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, StringComparisonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_string_comparison_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = StringComparisonOp::options(OperationT::<StringComparisonOp>::derived_this(
            this as *const OperationT<StringComparisonOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_string_comparison_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringComparisonOp>::input(this as *const OperationT<StringComparisonOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringComparisonOp>::input(this as *const OperationT<StringComparisonOp>, 1).base), *get_mut_string_comparison_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_comparison_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_string_comparison_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, StringFromCodePointAtOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_from_code_point_at_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_9(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringFromCodePointAtOp>::input(this as *const OperationT<StringFromCodePointAtOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringFromCodePointAtOp>::input(this as *const OperationT<StringFromCodePointAtOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_from_code_point_at_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_from_code_point_at_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, StringOrOddballStrictEqualOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_or_oddball_strict_equal_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_10(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringOrOddballStrictEqualOp>::input(this as *const OperationT<StringOrOddballStrictEqualOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringOrOddballStrictEqualOp>::input(this as *const OperationT<StringOrOddballStrictEqualOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_or_oddball_strict_equal_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_or_oddball_strict_equal_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, TruncateJSPrimitiveToWord32OrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = TruncateJSPrimitiveToWord32OrDeoptOp::options(OperationT::<
            TruncateJSPrimitiveToWord32OrDeoptOp,
        >::derived_this(
            this as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_feedback_source(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::input(this as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::input(this as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>, 1).base), *get_mut_js_primitive_kind_0(&raw mut options), *get_mut_js_primitive_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, WasmAllocateArrayOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_wasm_allocate_array_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = WasmAllocateArrayOp::options(OperationT::<WasmAllocateArrayOp>::derived_this(
            this as *const OperationT<WasmAllocateArrayOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_array_type(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WasmAllocateArrayOp>::input(this as *const OperationT<WasmAllocateArrayOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WasmAllocateArrayOp>::input(this as *const OperationT<WasmAllocateArrayOp>, 1).base), *get_mut_tuple_ref_5::<ArrayType>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_wasm_allocate_array_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_wasm_allocate_array_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, WeakCollectionGetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_weak_collection_get_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_11(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WeakCollectionGetOp>::input(this as *const OperationT<WeakCollectionGetOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WeakCollectionGetOp>::input(this as *const OperationT<WeakCollectionGetOp>, 1).base))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_weak_collection_get_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_weak_collection_get_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<2, Word64MulWideOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_word64_mul_wide_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Word64MulWideOp::options(OperationT::<Word64MulWideOp>::derived_this(
            this as *const OperationT<Word64MulWideOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_word64_mul_wide_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64MulWideOp>::input(this as *const OperationT<Word64MulWideOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64MulWideOp>::input(this as *const OperationT<Word64MulWideOp>, 1).base), *get_mut_word64_mul_wide_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_word64_mul_wide_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_word64_mul_wide_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, WordBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_word_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            WordBinopOp::options(OperationT::<WordBinopOp>::derived_this(this as *const OperationT<WordBinopOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_word_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WordBinopOp>::input(this as *const OperationT<WordBinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WordBinopOp>::input(this as *const OperationT<WordBinopOp>, 1).base), *get_mut_word_binop_op_kind_0(&raw mut options), *get_mut_word_binop_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_word_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_2_assemble_output_graph_word_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, ArraySetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_array_set_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options =
            ArraySetOp::options(OperationT::<ArraySetOp>::derived_this(this as *const OperationT<ArraySetOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_8_args_assembler_shared_flag(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ArraySetOp>::input_usize(this as *const OperationT<ArraySetOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ArraySetOp>::input_usize(this as *const OperationT<ArraySetOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ArraySetOp>::input_usize(this as *const OperationT<ArraySetOp>, 2).base), *get_mut_0_6::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(&raw mut options), *get_mut_1_6::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(&raw mut options), *get_mut_2_4::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(&raw mut options), *get_mut_3_2::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(&raw mut options), *get_mut_4_2::<ValueType, SharedFlag, optional<u8>, WriteBarrierKind, ArraySetOpKind>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_array_set_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_array_set_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<3, BigIntBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_bigint_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            BigIntBinopOp::options(OperationT::<BigIntBinopOp>::derived_this(this as *const OperationT<BigIntBinopOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_bigint_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BigIntBinopOp>::input_usize(this as *const OperationT<BigIntBinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BigIntBinopOp>::input_usize(this as *const OperationT<BigIntBinopOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<BigIntBinopOp>::input_usize(this as *const OperationT<BigIntBinopOp>, 2).base), *get_mut_bigint_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_bigint_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_bigint_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, CheckEqualsInternalizedStringOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_check_equals_internalized_string_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckEqualsInternalizedStringOp>::input_usize(this as *const OperationT<CheckEqualsInternalizedStringOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckEqualsInternalizedStringOp>::input_usize(this as *const OperationT<CheckEqualsInternalizedStringOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<CheckEqualsInternalizedStringOp>::input_usize(this as *const OperationT<CheckEqualsInternalizedStringOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_check_equals_internalized_string_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_check_equals_internalized_string_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, ConvertJSPrimitiveToObjectOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_convert_js_primitive_to_object_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options =
            ConvertJSPrimitiveToObjectOp::options(OperationT::<ConvertJSPrimitiveToObjectOp>::derived_this(
                this as *const OperationT<ConvertJSPrimitiveToObjectOp>,
            ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_convert_receiver_mode(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertJSPrimitiveToObjectOp>::input_usize(this as *const OperationT<ConvertJSPrimitiveToObjectOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertJSPrimitiveToObjectOp>::input_usize(this as *const OperationT<ConvertJSPrimitiveToObjectOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ConvertJSPrimitiveToObjectOp>::input_usize(this as *const OperationT<ConvertJSPrimitiveToObjectOp>, 2).base), *get_mut_convert_receiver_mode(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_convert_js_primitive_to_object_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_convert_js_primitive_to_object_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, GenericUnopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_generic_unop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options =
            GenericUnopOp::options(OperationT::<GenericUnopOp>::derived_this(this as *const OperationT<GenericUnopOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_generic_unop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericUnopOp>::input_usize(this as *const OperationT<GenericUnopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericUnopOp>::input_usize(this as *const OperationT<GenericUnopOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericUnopOp>::input_usize(this as *const OperationT<GenericUnopOp>, 2).base), *get_mut_generic_unop_op_kind_0(&raw mut options), *get_mut_generic_unop_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_generic_unop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_generic_unop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, MemoryCopyOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_memory_copy_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MemoryCopyOp>::input_usize(this as *const OperationT<MemoryCopyOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MemoryCopyOp>::input_usize(this as *const OperationT<MemoryCopyOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MemoryCopyOp>::input_usize(this as *const OperationT<MemoryCopyOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_memory_copy_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_memory_copy_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, MemoryFillOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_memory_fill_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_3(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MemoryFillOp>::input_usize(this as *const OperationT<MemoryFillOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MemoryFillOp>::input_usize(this as *const OperationT<MemoryFillOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MemoryFillOp>::input_usize(this as *const OperationT<MemoryFillOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_memory_fill_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_memory_fill_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, NewConsStringOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_new_cons_string_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_4(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<NewConsStringOp>::input_usize(this as *const OperationT<NewConsStringOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<NewConsStringOp>::input_usize(this as *const OperationT<NewConsStringOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<NewConsStringOp>::input_usize(this as *const OperationT<NewConsStringOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_new_cons_string_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_new_cons_string_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, SelectOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_select_closure_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options = SelectOp::options(OperationT::<SelectOp>::derived_this(this as *const OperationT<SelectOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_branch_hint(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SelectOp>::input_usize(this as *const OperationT<SelectOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SelectOp>::input_usize(this as *const OperationT<SelectOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<SelectOp>::input_usize(this as *const OperationT<SelectOp>, 2).base), *get_mut_0::<RegisterRepresentation, BranchHint, SelectOpImplementation>(&raw mut options), *get_mut_1::<RegisterRepresentation, BranchHint, SelectOpImplementation>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, BranchHint, SelectOpImplementation>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_select_closure_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> V<Any> {
        let mut options = SelectOp::options(OperationT::<SelectOp>::derived_this(this as *const OperationT<SelectOp>));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_6_args_assembler_machine_optimization_reducer(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<SelectOp>::input_usize(this as *const OperationT<SelectOp>, 0).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<SelectOp>::input_usize(this as *const OperationT<SelectOp>, 1).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<SelectOp>::input_usize(this as *const OperationT<SelectOp>, 2).base), *get_mut_0::<RegisterRepresentation, BranchHint, SelectOpImplementation>(&raw mut options), *get_mut_1::<RegisterRepresentation, BranchHint, SelectOpImplementation>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, BranchHint, SelectOpImplementation>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_select_closure_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_select_closure_dead_code_elimination_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_select_closure_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<Any> {
        Self::explode_impl_3_assemble_output_graph_select_closure_machine_optimization_reducer(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, Simd128LaneMemoryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_simd128_lane_memory_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = Simd128LaneMemoryOp::options(OperationT::<Simd128LaneMemoryOp>::derived_this(
            this as *const OperationT<Simd128LaneMemoryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_8_args_assembler_load_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LaneMemoryOp>::input_usize(this as *const OperationT<Simd128LaneMemoryOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LaneMemoryOp>::input_usize(this as *const OperationT<Simd128LaneMemoryOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128LaneMemoryOp>::input_usize(this as *const OperationT<Simd128LaneMemoryOp>, 2).base), *get_mut_0_6::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(&raw mut options), *get_mut_1_6::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(&raw mut options), *get_mut_2_4::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(&raw mut options), *get_mut_3_2::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(&raw mut options), *get_mut_4_2::<Simd128LaneMemoryOpMode, LoadOpKind, LaneKind, u8, i32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_simd128_lane_memory_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_simd128_lane_memory_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<3, Simd128TernaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_simd128_ternary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd128TernaryOp::options(OperationT::<Simd128TernaryOp>::derived_this(
            this as *const OperationT<Simd128TernaryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_simd128_ternary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128TernaryOp>::input_usize(this as *const OperationT<Simd128TernaryOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128TernaryOp>::input_usize(this as *const OperationT<Simd128TernaryOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd128TernaryOp>::input_usize(this as *const OperationT<Simd128TernaryOp>, 2).base), *get_mut_simd128_ternary_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_simd128_ternary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_simd128_ternary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, Simd256TernaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_simd256_ternary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Simd256TernaryOp::options(OperationT::<Simd256TernaryOp>::derived_this(
            this as *const OperationT<Simd256TernaryOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_simd256_ternary_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256TernaryOp>::input_usize(this as *const OperationT<Simd256TernaryOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256TernaryOp>::input_usize(this as *const OperationT<Simd256TernaryOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Simd256TernaryOp>::input_usize(this as *const OperationT<Simd256TernaryOp>, 2).base), *get_mut_simd256_ternary_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_simd256_ternary_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_simd256_ternary_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, StringConcatOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_concat_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_5(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringConcatOp>::input_usize(this as *const OperationT<StringConcatOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringConcatOp>::input_usize(this as *const OperationT<StringConcatOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringConcatOp>::input_usize(this as *const OperationT<StringConcatOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_concat_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_concat_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringIndexOfOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_index_of_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_6(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringIndexOfOp>::input_usize(this as *const OperationT<StringIndexOfOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringIndexOfOp>::input_usize(this as *const OperationT<StringIndexOfOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringIndexOfOp>::input_usize(this as *const OperationT<StringIndexOfOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_index_of_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_index_of_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringSliceOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_slice_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_7(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringSliceOp>::input_usize(this as *const OperationT<StringSliceOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringSliceOp>::input_usize(this as *const OperationT<StringSliceOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringSliceOp>::input_usize(this as *const OperationT<StringSliceOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_slice_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_slice_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringSubstringOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_substring_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_8(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringSubstringOp>::input_usize(this as *const OperationT<StringSubstringOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringSubstringOp>::input_usize(this as *const OperationT<StringSubstringOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringSubstringOp>::input_usize(this as *const OperationT<StringSubstringOp>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_substring_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_string_substring_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringToCaseIntlOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_string_to_case_intl_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = StringToCaseIntlOp::options(OperationT::<StringToCaseIntlOp>::derived_this(
            this as *const OperationT<StringToCaseIntlOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_string_to_case_intl_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringToCaseIntlOp>::input_usize(this as *const OperationT<StringToCaseIntlOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringToCaseIntlOp>::input_usize(this as *const OperationT<StringToCaseIntlOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringToCaseIntlOp>::input_usize(this as *const OperationT<StringToCaseIntlOp>, 2).base), *get_mut_string_to_case_intl_op_kind_0(&raw mut options), *get_mut_string_to_case_intl_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_to_case_intl_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_string_to_case_intl_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, ToNumberOrNumericOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_to_number_or_numeric_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = ToNumberOrNumericOp::options(OperationT::<ToNumberOrNumericOp>::derived_this(
            this as *const OperationT<ToNumberOrNumericOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_object_conversion(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ToNumberOrNumericOp>::input_usize(this as *const OperationT<ToNumberOrNumericOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ToNumberOrNumericOp>::input_usize(this as *const OperationT<ToNumberOrNumericOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<ToNumberOrNumericOp>::input_usize(this as *const OperationT<ToNumberOrNumericOp>, 2).base), *get_mut_object_conversion_0(&raw mut options), *get_mut_object_conversion_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_to_number_or_numeric_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_to_number_or_numeric_closure_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, TransitionAndStoreArrayElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_transition_and_store_array_element_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        let mut options =
            TransitionAndStoreArrayElementOp::options(OperationT::<TransitionAndStoreArrayElementOp>::derived_this(
                this as *const OperationT<TransitionAndStoreArrayElementOp>,
            ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_map(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionAndStoreArrayElementOp>::input_usize(this as *const OperationT<TransitionAndStoreArrayElementOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionAndStoreArrayElementOp>::input_usize(this as *const OperationT<TransitionAndStoreArrayElementOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionAndStoreArrayElementOp>::input_usize(this as *const OperationT<TransitionAndStoreArrayElementOp>, 2).base), *get_mut_0::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(&raw mut options), *get_mut_1::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(&raw mut options), *get_mut_2_2::<TransitionAndStoreArrayElementOpKind, MaybeHandle<Map>, MaybeHandle<Map>>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_transition_and_store_array_element_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_transition_and_store_array_element_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, TransitionElementsKindOrCheckMapOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_transition_elements_kind_or_check_map_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = TransitionElementsKindOrCheckMapOp::options(
            OperationT::<TransitionElementsKindOrCheckMapOp>::derived_this(
                this as *const OperationT<TransitionElementsKindOrCheckMapOp>,
            ),
        );
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_elements_transition_with_multiple_sources(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionElementsKindOrCheckMapOp>::input_usize(this as *const OperationT<TransitionElementsKindOrCheckMapOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionElementsKindOrCheckMapOp>::input_usize(this as *const OperationT<TransitionElementsKindOrCheckMapOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<TransitionElementsKindOrCheckMapOp>::input_usize(this as *const OperationT<TransitionElementsKindOrCheckMapOp>, 2).base), *get_mut_elements_transition_with_multiple_sources(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_transition_elements_kind_or_check_map_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_transition_elements_kind_or_check_map_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, Word64Add3Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_word64_add3_op(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_op_index_9(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_word64_add3_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_word64_add3_op(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<3, WordBinopDeoptOnOverflowOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_word_binop_deopt_on_overflow_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence<usize>,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = WordBinopDeoptOnOverflowOp::options(OperationT::<WordBinopDeoptOnOverflowOp>::derived_this(
            this as *const OperationT<WordBinopDeoptOnOverflowOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_7_args_assembler_feedback_source(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WordBinopDeoptOnOverflowOp>::input_usize(this as *const OperationT<WordBinopDeoptOnOverflowOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WordBinopDeoptOnOverflowOp>::input_usize(this as *const OperationT<WordBinopDeoptOnOverflowOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<WordBinopDeoptOnOverflowOp>::input_usize(this as *const OperationT<WordBinopDeoptOnOverflowOp>, 2).base), *get_mut_0_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(&raw mut options), *get_mut_1_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(&raw mut options), *get_mut_2_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(&raw mut options), *get_mut_3_tuple::<WordBinopDeoptOnOverflowOpKind, WordRepresentation, FeedbackSource, CheckForMinusZeroMode>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_word_binop_deopt_on_overflow_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_3_assemble_output_graph_word_binop_deopt_on_overflow_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<4, GenericBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_generic_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = GenericBinopOp::options(OperationT::<GenericBinopOp>::derived_this(
            this as *const OperationT<GenericBinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_generic_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericBinopOp>::input_usize_3(this as *const OperationT<GenericBinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericBinopOp>::input_usize_3(this as *const OperationT<GenericBinopOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericBinopOp>::input_usize_3(this as *const OperationT<GenericBinopOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<GenericBinopOp>::input_usize_3(this as *const OperationT<GenericBinopOp>, 3).base), *get_mut_generic_binop_op_kind_0(&raw mut options), *get_mut_generic_binop_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_generic_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_4_assemble_output_graph_generic_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<4, LoadDataViewElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_load_data_view_element_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = LoadDataViewElementOp::options(OperationT::<LoadDataViewElementOp>::derived_this(
            this as *const OperationT<LoadDataViewElementOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_op_index_external_array_type(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDataViewElementOp>::input_usize_3(this as *const OperationT<LoadDataViewElementOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDataViewElementOp>::input_usize_3(this as *const OperationT<LoadDataViewElementOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDataViewElementOp>::input_usize_3(this as *const OperationT<LoadDataViewElementOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDataViewElementOp>::input_usize_3(this as *const OperationT<LoadDataViewElementOp>, 3).base), *get_mut_tuple_ref_4(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_load_data_view_element_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_4_assemble_output_graph_load_data_view_element_closure_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<4, LoadDictionaryFieldOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_load_dictionary_field_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = LoadDictionaryFieldOp::options(OperationT::<LoadDictionaryFieldOp>::derived_this(
            this as *const OperationT<LoadDictionaryFieldOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_9_args_assembler_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDictionaryFieldOp>::input_usize_3(this as *const OperationT<LoadDictionaryFieldOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDictionaryFieldOp>::input_usize_3(this as *const OperationT<LoadDictionaryFieldOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDictionaryFieldOp>::input_usize_3(this as *const OperationT<LoadDictionaryFieldOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadDictionaryFieldOp>::input_usize_3(this as *const OperationT<LoadDictionaryFieldOp>, 3).base), *get_mut_0_6::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(&raw mut options), *get_mut_1_6::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(&raw mut options), *get_mut_2_4::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(&raw mut options), *get_mut_3_2::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(&raw mut options), *get_mut_4_2::<usize, NameRef, FeedbackSource, bool, LazyDeoptOnThrow>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_load_dictionary_field_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_4_assemble_output_graph_load_dictionary_field_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<4, LoadTypedElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_load_typed_element_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = LoadTypedElementOp::options(OperationT::<LoadTypedElementOp>::derived_this(
            this as *const OperationT<LoadTypedElementOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_op_index_external_array_type_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadTypedElementOp>::input_usize_3(this as *const OperationT<LoadTypedElementOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadTypedElementOp>::input_usize_3(this as *const OperationT<LoadTypedElementOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadTypedElementOp>::input_usize_3(this as *const OperationT<LoadTypedElementOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<LoadTypedElementOp>::input_usize_3(this as *const OperationT<LoadTypedElementOp>, 3).base), *get_mut_tuple_ref_4(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_load_typed_element_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_4_assemble_output_graph_load_typed_element_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<4, Word32PairBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_word32_pair_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Word32PairBinopOp::options(OperationT::<Word32PairBinopOp>::derived_this(
            this as *const OperationT<Word32PairBinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_op_index_word32_pair_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word32PairBinopOp>::input_usize_3(this as *const OperationT<Word32PairBinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word32PairBinopOp>::input_usize_3(this as *const OperationT<Word32PairBinopOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word32PairBinopOp>::input_usize_3(this as *const OperationT<Word32PairBinopOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word32PairBinopOp>::input_usize_3(this as *const OperationT<Word32PairBinopOp>, 3).base), *get_mut_word32_pair_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_word32_pair_binop_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_4_assemble_output_graph_word32_pair_binop_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<4, Word64AddSub128BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> V<Word64Pair> {
        let mut options = Word64AddSub128BinopOp::options(OperationT::<Word64AddSub128BinopOp>::derived_this(
            this as *const OperationT<Word64AddSub128BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer::call_with_5_args_stack_bottom(
            &raw const fn_,
            OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(
                mapper,
                OperationT::<Word64AddSub128BinopOp>::input_usize_3(
                    this as *const OperationT<Word64AddSub128BinopOp>,
                    0,
                )
                .base,
            ),
            OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(
                mapper,
                OperationT::<Word64AddSub128BinopOp>::input_usize_3(
                    this as *const OperationT<Word64AddSub128BinopOp>,
                    1,
                )
                .base,
            ),
            OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(
                mapper,
                OperationT::<Word64AddSub128BinopOp>::input_usize_3(
                    this as *const OperationT<Word64AddSub128BinopOp>,
                    2,
                )
                .base,
            ),
            OutputGraphAssemblerGraphEmitterBranchEliminationReducer::map(
                mapper,
                OperationT::<Word64AddSub128BinopOp>::input_usize_3(
                    this as *const OperationT<Word64AddSub128BinopOp>,
                    3,
                )
                .base,
            ),
            *get_mut_word64_add_sub128_binop_op_kind(&raw mut options),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = Word64AddSub128BinopOp::options(OperationT::<Word64AddSub128BinopOp>::derived_this(
            this as *const OperationT<Word64AddSub128BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_5_args_assembler_dead_code_elimination_reducer_op_index_word64_add_sub128_binop_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 3).base), *get_mut_word64_add_sub128_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> V<Word64Pair> {
        let mut options = Word64AddSub128BinopOp::options(OperationT::<Word64AddSub128BinopOp>::derived_this(
            this as *const OperationT<Word64AddSub128BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_5_args_assembler_machine_optimization_reducer(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 0).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 1).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 2).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 3).base), *get_mut_word64_add_sub128_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_word64_add_sub128_binop_closure_reducer_base(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: *mut OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    ) -> V<Word64Pair> {
        Self::explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_reducer_base(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter_dead_code_elimination_reducer(this, fn_, mapper, rt::zeroed!(integer_sequence_4<usize>), rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<Word64Pair> {
        Self::explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter_machine_optimization_reducer(this, fn_, mapper, rt::zeroed!(integer_sequence_4<usize>), rt::zeroed!(integer_sequence_1))
    }
}

impl FixedArityOperationT<5, MaybeGrowFastElementsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_5_assemble_output_graph_maybe_grow_fast_elements_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_5<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = MaybeGrowFastElementsOp::options(OperationT::<MaybeGrowFastElementsOp>::derived_this(
            this as *const OperationT<MaybeGrowFastElementsOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_7_args_assembler_grow_fast_elements_mode(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MaybeGrowFastElementsOp>::input_usize_5(this as *const OperationT<MaybeGrowFastElementsOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MaybeGrowFastElementsOp>::input_usize_5(this as *const OperationT<MaybeGrowFastElementsOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MaybeGrowFastElementsOp>::input_usize_5(this as *const OperationT<MaybeGrowFastElementsOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MaybeGrowFastElementsOp>::input_usize_5(this as *const OperationT<MaybeGrowFastElementsOp>, 3).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<MaybeGrowFastElementsOp>::input_usize_5(this as *const OperationT<MaybeGrowFastElementsOp>, 4).base), *get_mut_grow_fast_elements_mode_0(&raw mut options), *get_mut_grow_fast_elements_mode_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_5_assemble_output_graph_maybe_grow_fast_elements_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_5_assemble_output_graph_maybe_grow_fast_elements_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_5<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<5, StoreDataViewElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_5_assemble_output_graph_store_data_view_element_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_5<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = StoreDataViewElementOp::options(OperationT::<StoreDataViewElementOp>::derived_this(
            this as *const OperationT<StoreDataViewElementOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreDataViewElementOp>::input_usize_5(this as *const OperationT<StoreDataViewElementOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreDataViewElementOp>::input_usize_5(this as *const OperationT<StoreDataViewElementOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreDataViewElementOp>::input_usize_5(this as *const OperationT<StoreDataViewElementOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreDataViewElementOp>::input_usize_5(this as *const OperationT<StoreDataViewElementOp>, 3).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreDataViewElementOp>::input_usize_5(this as *const OperationT<StoreDataViewElementOp>, 4).base), *get_mut_tuple_ref_4(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_5_assemble_output_graph_store_data_view_element_closure_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_5_assemble_output_graph_store_data_view_element_closure_graph_emitter(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_5<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<5, StoreTypedElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_5_assemble_output_graph_store_typed_element_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_5<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = StoreTypedElementOp::options(OperationT::<StoreTypedElementOp>::derived_this(
            this as *const OperationT<StoreTypedElementOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_op_index_2(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreTypedElementOp>::input_usize_5(this as *const OperationT<StoreTypedElementOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreTypedElementOp>::input_usize_5(this as *const OperationT<StoreTypedElementOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreTypedElementOp>::input_usize_5(this as *const OperationT<StoreTypedElementOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreTypedElementOp>::input_usize_5(this as *const OperationT<StoreTypedElementOp>, 3).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StoreTypedElementOp>::input_usize_5(this as *const OperationT<StoreTypedElementOp>, 4).base), *get_mut_tuple_ref_4(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_5_assemble_output_graph_store_typed_element_closure(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_5_assemble_output_graph_store_typed_element_closure(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_5<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<6, StringLocaleCompareIntlOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_6(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
        p3: integer_sequence_6,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = StringLocaleCompareIntlOp::options(OperationT::<StringLocaleCompareIntlOp>::derived_this(
            this as *const OperationT<StringLocaleCompareIntlOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_7_args_assembler_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLocaleCompareIntlOp>::input_string_locale_compare_intl_op(this as *const OperationT<StringLocaleCompareIntlOp>, 0).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLocaleCompareIntlOp>::input_string_locale_compare_intl_op(this as *const OperationT<StringLocaleCompareIntlOp>, 1).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLocaleCompareIntlOp>::input_string_locale_compare_intl_op(this as *const OperationT<StringLocaleCompareIntlOp>, 2).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLocaleCompareIntlOp>::input_string_locale_compare_intl_op(this as *const OperationT<StringLocaleCompareIntlOp>, 3).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLocaleCompareIntlOp>::input_string_locale_compare_intl_op(this as *const OperationT<StringLocaleCompareIntlOp>, 4).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, OperationT::<StringLocaleCompareIntlOp>::input_string_locale_compare_intl_op(this as *const OperationT<StringLocaleCompareIntlOp>, 5).base), *get_mut_lazy_deopt_on_throw(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_6(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        Self::explode_impl_6(this, fn_, mapper, rt::zeroed!(integer_sequence_6), rt::zeroed!(integer_sequence_1))
    }
}

impl LoadOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_7_args_assembler_i32(
            &raw const fn_,
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::base(this)),
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<
                AssemblerDeadCodeEliminationReducer,
            >(mapper, Self::index(this)),
            (*this).kind,
            (*this).loaded_rep,
            (*this).result_rep,
            (*this).offset,
            (*this).element_size_log2,
        )
    }
}

impl AtomicRMWOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_9_args_assembler_optional_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::base(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::index(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::value(this)), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::expected(this)), (*this).bin_op, (*this).in_out_rep, (*this).memory_rep, (*this).memory_access_kind, (*this).base_rep)
    }
}

impl AtomicWord32PairOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_8_args_assembler_optional_op_index(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::base(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::index(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::value_low(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::value_high(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::expected_low(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::expected_high(this).base), (*this).kind, (*this).offset)
    }
}

impl StoreOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_11_args_stack_bottom(
            &raw const fn_,
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::base(this)),
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<
                AssemblerDeadCodeEliminationReducer,
            >(mapper, Self::index(this)),
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::value(this)),
            (*this).kind,
            (*this).stored_rep,
            (*this).write_barrier,
            Self::memory_order(this),
            (*this).offset,
            (*this).element_size_log2,
            (*this).maybe_initializing_or_transitioning,
            Self::trusted_pointer_tag(this),
        )
    }
}

impl JSStackCheckOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_js_stack_check_op_kind(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::native_context(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::frame_state(this).base), (*this).kind)
    }
}

impl TrapIfOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter_dead_code_elimination_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_trap_id_bool(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::condition(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::frame_state(this).base), (*this).negated, (*this).trap_id)
    }

    #[inline(always)]
    pub unsafe fn explode_graph_emitter_machine_optimization_reducer(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomMachineOptimizationReducer,
    ) -> V<None_> {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer::call_with_4_args_assembler_machine_optimization_reducer_optional_op_index(&raw const fn_, OutputGraphAssemblerStackBottomMachineOptimizationReducer::map(mapper, Self::condition(this).base), OutputGraphAssemblerStackBottomMachineOptimizationReducer::map_optional_op_index::<AssemblerMachineOptimizationReducer>(mapper, Self::frame_state(this).base), (*this).negated, (*this).trap_id)
    }
}

impl WasmTrapOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_trap_id(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::frame_state(this).base), (*this).trap_id)
    }
}

impl TailCallOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        let mapped_callee = OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::callee(this));
        let mut mapped_arguments = rt::room!(SmallVector<OpIndex, 16>);
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_vector::<
            16,
            { INLINE_SIZE_16 },
            AssemblerDeadCodeEliminationReducer,
        >(&raw mut mapped_arguments, mapper, Self::arguments(this));
        let _mapped_arguments = rt::guard(&raw mut mapped_arguments);
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_ts_call_descriptor(&raw const fn_, mapped_callee, vector_of::<SmallVector<OpIndex, 16>, OpIndex>(&raw mut mapped_arguments), (*this).descriptor)
    }
}

impl ReturnOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        let mapped_pop_count =
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::pop_count(this).base);
        let mut mapped_return_values = rt::room!(SmallVector<OpIndex, 4>);
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_vector::<
            4,
            { INLINE_SIZE_4 },
            AssemblerDeadCodeEliminationReducer,
        >(&raw mut mapped_return_values, mapper, Self::return_values(this));
        let _mapped_return_values = rt::guard(&raw mut mapped_return_values);
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_vector(&raw const fn_, mapped_pop_count, vector_of::<SmallVector<OpIndex, 4>, OpIndex>(&raw mut mapped_return_values))
    }
}

impl MakeTupleOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        let mut mapped_inputs = rt::room!(SmallVector<OpIndex, 4>);
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_vector::<
            4,
            { INLINE_SIZE_4 },
            AssemblerDeadCodeEliminationReducer,
        >(&raw mut mapped_inputs, mapper, OperationT::<Self>::inputs_2(this as *const OperationT<Self>));
        let _mapped_inputs = rt::guard(&raw mut mapped_inputs);
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_args_stack_bottom_op_index_vector(&raw const fn_, vector_of::<SmallVector<OpIndex, 4>, OpIndex>(&raw mut mapped_inputs))
    }
}

impl DebugPrintOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_register_representation(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::value(this)), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::label(this).base), (*this).rep)
    }
}

impl CompareMapsOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_map_ref(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::heap_object(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::map(this).base), (*this).maps)
    }
}

impl CheckMapsOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_check_maps_flags(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::heap_object(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::frame_state(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::map(this).base), (*this).maps, (*this).flags, (*this).feedback)
    }
}

impl FastApiCallOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        let mapped_frame_state = V::<LazyFrameState>::from_op_index(
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::frame_state(this).base),
        );
        let mapped_data_argument =
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::data_argument(this).base);
        let mapped_context = V::<Context>::from_op_index(
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::context(this).base),
        );
        let mut mapped_arguments = rt::room!(SmallVector<OpIndex, 8>);
        OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_vector::<
            8,
            { INLINE_SIZE_8 },
            AssemblerDeadCodeEliminationReducer,
        >(&raw mut mapped_arguments, mapper, Self::arguments(this));
        let _mapped_arguments = rt::guard(&raw mut mapped_arguments);
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_6_args_assembler_dead_code_elimination_reducer_fast_api_call_parameters(&raw const fn_, mapped_frame_state, mapped_data_argument, mapped_context, vector_of::<SmallVector<OpIndex, 8>, OpIndex>(&raw mut mapped_arguments), (*this).parameters, (*this).out_reps)
    }
}

impl AssertNotNullOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_trap_id_value_type(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::object(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::frame_state(this).base), (*this).type_, (*this).trap_id)
    }
}

impl WasmTypeCheckOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_3_args_assembler_dead_code_elimination_reducer_wasm_type_check_config(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::object(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::rtt(this).base), (*this).config)
    }
}

impl WasmTypeCastOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_wasm_type_check_config(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::object(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::rtt(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::frame_state(this).base), (*this).config)
    }
}

impl StructGetOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_8_args_assembler_i32(
            &raw const fn_,
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::object(this).base),
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<
                AssemblerDeadCodeEliminationReducer,
            >(mapper, Self::frame_state(this).base),
            (*this).type_,
            (*this).type_index,
            (*this).field_index,
            (*this).is_signed,
            (*this).null_check,
            (*this).memory_order,
        )
    }
}

impl StructSetOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_10_args_stack_bottom(
            &raw const fn_,
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::object(this).base),
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::value(this).base),
            OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<
                AssemblerDeadCodeEliminationReducer,
            >(mapper, Self::frame_state(this).base),
            (*this).type_,
            (*this).type_index,
            (*this).field_index,
            (*this).null_check(),
            (*this).memory_order,
            (*this).write_barrier,
            (*this).kind(),
        )
    }
}

impl StructAtomicRMWOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_9_args_assembler_bin_op(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::object(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::value(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::expected(this)), (*this).bin_op, (*this).type_, (*this).type_index, (*this).field_index, (*this).null_check, (*this).memory_order)
    }
}

impl ArrayAtomicRMWOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_8_args_assembler_bin_op(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::array(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::index(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::value(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::expected(this).base), (*this).bin_op, (*this).element_type, (*this).is_shared, (*this).memory_order)
    }
}

impl ArrayLengthOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: *mut OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    ) -> OpIndex {
        AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer::call_with_4_args_assembler_dead_code_elimination_reducer_shared_flag(&raw const fn_, OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map(mapper, Self::array(this).base), OutputGraphAssemblerStackBottomDeadCodeEliminationReducer::map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(mapper, Self::frame_state(this).base), (*this).null_check, (*this).shared_base)
    }
}
