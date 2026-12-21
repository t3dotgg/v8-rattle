// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operations.h

use crate::lib::tuple::{
    get_mut_0, get_mut_0_5, get_mut_0_tuple, get_mut_1, get_mut_1_5, get_mut_1_tuple, get_mut_2_2, get_mut_2_5,
    get_mut_2_tuple, get_mut_3_2, get_mut_3_tuple, get_mut_4_2, get_mut_array, get_mut_handle, get_mut_tuple_ref_3,
    get_mut_tuple_ref_4, get_mut_tuple_ref_5,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4,
    integer_sequence_5,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::vector_of;
use crate::src::compiler::turboshaft::copying_phase::{
    AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
    AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
    AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
    OutputGraphAssemblerGraphEmitterBranchEliminationReducer,
    OutputGraphAssemblerStackBottomDeadCodeEliminationReducer,
    OutputGraphAssemblerStackBottomMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::graph::{Graph, allocate_op_storage};
use crate::src::compiler::turboshaft::index::{Float64, LazyFrameState, None_, OpIndex, ShadowyOpIndexVectorWrapper, V};
use crate::src::compiler::turboshaft::operations::{
    A1, A11F8, AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp,
    ArrayLengthOp, ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, B0100, B11F8,
    BigIntBinopOp, BigIntComparisonOp, BigIntUnaryOp, BitcastWord32PairToFloat64Op, C1, CatchBlockBeginOp, ChangeOp,
    ChangeOrDeoptOp, CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ConstantOp, ConvertJSPrimitiveToObjectOp,
    ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp, ConvertUntaggedToJSPrimitiveOp,
    ConvertWordToSmiOrDeoptOp, D0, D0100, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp, DeoptimizeOp,
    DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp, FindOrderedHashEntryOp,
    FixedArityOperationT, Float64SameValueOp, FloatBinopOp, FloatIsOp, FloatUnaryOp, FrameConstantOp, GenericBinopOp,
    GenericUnopOp, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp,
    LoadMessageOp, LoadOp, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp,
    LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp,
    MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewConsStringOp, NullOp, ObjectIsNumericValueOp,
    ObjectIsOp, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedUnaryOp, PauseOp, PhiOp,
    PrepareForLoopOp, ProcessWasmArgumentOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp,
    SameValueOp, SelectOp, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp,
    Simd128ConstantOp, Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp,
    Simd128LoadTransformOp, Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp,
    Simd128SplatOp, Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp,
    Simd256Extract128LaneOp, Simd256LoadTransformOp, Simd256PermqOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp,
    Simd256SplatOp, Simd256TernaryOp, Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp,
    StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op,
    StringAtOp, StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StructAtomicRMWOp, StructGetOp, StructSetOp, TaggedBitcastOp, TailCallOp,
    ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op,
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp, WordUnaryOp,
};
use crate::src::compiler::turboshaft::representations::WordRepresentation;
use crate::src::copies::lib::tuple::{
    get_mut_abort_reason, get_mut_allocation_type_0, get_mut_allocation_type_1, get_mut_arguments_length_op_kind_0,
    get_mut_arguments_length_op_kind_1, get_mut_bigint_binop_op_kind, get_mut_bigint_comparison_op_kind,
    get_mut_bigint_unary_op_kind, get_mut_bool_0_bool, get_mut_bool_0_deoptimize_parameters, get_mut_bool_1,
    get_mut_constant_op_kind_0, get_mut_constant_op_kind_1, get_mut_convert_op_kind_0, get_mut_convert_op_kind_1,
    get_mut_convert_receiver_mode, get_mut_create_arguments_type_0, get_mut_create_arguments_type_1,
    get_mut_double_array_min_max_op_kind, get_mut_elements_kind, get_mut_elements_transition,
    get_mut_elements_transition_with_multiple_sources, get_mut_external_pointer_tag_range, get_mut_feedback_source,
    get_mut_find_ordered_hash_entry_op_kind, get_mut_float_binop_op_kind_0, get_mut_float_binop_op_kind_1,
    get_mut_float_unary_op_kind_0, get_mut_float_unary_op_kind_1, get_mut_frame_constant_op_kind,
    get_mut_generic_binop_op_kind_0, get_mut_generic_binop_op_kind_1, get_mut_generic_unop_op_kind_0,
    get_mut_generic_unop_op_kind_1, get_mut_grow_fast_elements_mode_0, get_mut_grow_fast_elements_mode_1,
    get_mut_i32_0_i32_tuple, get_mut_js_primitive_kind_0, get_mut_js_primitive_kind_1, get_mut_js_stack_check_op_kind,
    get_mut_lazy_deopt_on_throw, get_mut_load_op_kind_0, get_mut_load_op_kind_1, get_mut_map_ref,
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
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerDeadCodeEliminationReducer, AssemblerMachineOptimizationReducer,
};
use rt::{Place as _, Ptr, Text as _};

pub const OP_MASK_T_VALUE: usize = 1099511627859;

impl A11F8 {
    pub const VALUE: usize = 1294784892869017683;
}

impl B11F8 {
    pub const VALUE: usize = 1294784897163984979;
}

impl D0 {
    pub const VALUE: usize = 19756849561683;
}

impl A1 {
    pub const VALUE: usize = 281474976710739;
}

impl C1 {
    pub const VALUE: usize = 282574488338515;
}

impl B0100 {
    pub const VALUE: usize = 72057598332895315;
}

impl D0100 {
    pub const VALUE: usize = 72077350887489619;
}

impl OperationT<PhiOp> {
    #[inline]
    pub unsafe fn make_word_representation(
        graph: Ptr<Graph>,
        input_count: usize,
        args: ShadowyOpIndexVectorWrapper,
        args_2: WordRepresentation,
    ) -> Ptr<PhiOp> {
        let ptr = allocate_op_storage(graph, Self::storage_slot_count(input_count));
        let result = ptr.cast::<PhiOp>();
        result.construct(args.to_op_index_vector(), args_2.base);
        // If this DCHECK fails, then the number of inputs specified in the
        // operation constructor and in the static New function disagree.
        // DCHECK_EQ(input_count, result->Operation::input_count);
        result
    }
}

impl FixedArityOperationT<0, ArgumentsLengthOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_arguments_length_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_i32(
            *get_mut_arguments_length_op_kind_0(options.p()),
            *get_mut_arguments_length_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_arguments_length_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_arguments_length_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<0, CatchBlockBeginOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_catch_block_begin_closure(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> V<Object> {
        fn_.call_stack_bottom()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_catch_block_begin_closure(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> V<Object> {
        self.explode_impl_assemble_output_graph_catch_block_begin_closure(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, CommentOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_comment_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_str(*get_mut_tuple_ref_4(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_comment_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_comment_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, ConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_constant_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_constant_op_storage(
            *get_mut_constant_op_kind_0(options.p()),
            *get_mut_constant_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_constant_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<0, DeadOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_dead_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_2()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_dead_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_dead_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, DebugBreakOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_debug_break_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_3()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_debug_break_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_debug_break_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, FrameConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_frame_constant_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_frame_constant_op_kind(*get_mut_frame_constant_op_kind(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_frame_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_frame_constant_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, GetContinuationPreservedEmbedderDataOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_get_continuation_preserved_embedder_data_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_4()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_get_continuation_preserved_embedder_data_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_get_continuation_preserved_embedder_data_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, LoadRootRegisterOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_load_root_register_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_5()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_load_root_register_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_load_root_register_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, LoadStackPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_load_stack_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_6()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_load_stack_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_load_stack_pointer_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, MajorGCForCompilerTestingOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_major_gc_for_compiler_testing_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_7()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_major_gc_for_compiler_testing_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_major_gc_for_compiler_testing_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, MemoryBarrierOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_memory_barrier_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_atomic_memory_order(*get_mut_tuple_ref_5(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_memory_barrier_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_memory_barrier_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, NullOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_null_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_value_type(*get_mut_value_type(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_null_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_null_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, OsrValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_osr_value_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_i32(*get_mut_i32_0_i32_tuple(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_osr_value_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_osr_value_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, PauseOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_pause_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_8()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_pause_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_pause_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, RootConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_root_constant_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_root_index(*get_mut_root_index(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_root_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_root_constant_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, RuntimeAbortOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_runtime_abort_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_abort_reason(*get_mut_abort_reason(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_runtime_abort_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_runtime_abort_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, Simd128ConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_simd128_constant_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_u8(*get_mut_array(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_simd128_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_simd128_constant_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, Simd256ConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_simd256_constant_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_u8_2(*get_mut_array(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_simd256_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_simd256_constant_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, StackSlotOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_stack_slot_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_bool_i32(
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_stack_slot_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_stack_slot_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<0, UnreachableOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_unreachable_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_9()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_unreachable_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_unreachable_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, WasmFXArgBufferOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_wasm_fx_arg_buffer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_stack_bottom_10()
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_wasm_fx_arg_buffer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_assemble_output_graph_wasm_fx_arg_buffer_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<0, WasmIncCoverageCounterOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_wasm_inc_coverage_counter_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_usize(*get_mut_usize(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_wasm_inc_coverage_counter_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_wasm_inc_coverage_counter_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<0, WasmStackCheckOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_wasm_stack_check_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_args_stack_bottom_js_stack_check_op_kind(*get_mut_js_stack_check_op_kind(options.p()))
    }

    #[inline(always)]
    pub unsafe fn explode_0_assemble_output_graph_wasm_stack_check_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_wasm_stack_check_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, AbortCSADcheckOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_abort_csa_dcheck_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_abort_csa_dcheck_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_abort_csa_dcheck_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, AllocateOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_allocate_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_allocation_alignment(
            mapper.map(self.input(0).base),
            *get_mut_allocation_type_0(options.p()),
            *get_mut_allocation_type_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_allocate_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_allocate_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, AnyConvertExternOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_any_convert_extern_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_bool_op_index(
            mapper.map(self.input(0).base),
            *get_mut_shared_flag_0(options.p()),
            *get_mut_shared_flag_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_any_convert_extern_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_any_convert_extern_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, AssumeMapOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_assume_map_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_map_ref(
            mapper.map(self.input(0).base),
            *get_mut_map_ref(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_assume_map_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_assume_map_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, BigIntUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_bigint_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_bigint_unary_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_bigint_unary_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_bigint_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_bigint_unary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, ChangeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_change_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_register_representation(
            mapper.map(self.input(0).base),
            *get_mut_0_tuple(options.p()),
            *get_mut_1_tuple(options.p()),
            *get_mut_2_tuple(options.p()),
            *get_mut_3_tuple(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_change_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_change_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<1, CheckMaglevTypeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_check_maglev_type_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_node_type(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_3(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_check_maglev_type_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_check_maglev_type_closure_graph_emitter(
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
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_bool(
            mapper.map(self.input(0).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_check_turboshaft_type_of_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_check_turboshaft_type_of_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<1, ConvertJSPrimitiveToUntaggedOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_convert_js_primitive_to_untagged_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_input_assumptions_untagged_kind(
            mapper.map(self.input(0).base),
            *get_mut_untagged_kind_0(options.p()),
            *get_mut_untagged_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_convert_js_primitive_to_untagged_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_convert_js_primitive_to_untagged_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ConvertOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_convert_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_convert_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_convert_op_kind_0(options.p()),
            *get_mut_convert_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_convert_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_convert_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_convert_untagged_to_js_primitive_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_input_interpretation_js_primitive_kind(
            mapper.map(self.input(0).base),
            *get_mut_0_tuple(options.p()),
            *get_mut_1_tuple(options.p()),
            *get_mut_2_tuple(options.p()),
            *get_mut_3_tuple(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_convert_untagged_to_js_primitive_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_convert_untagged_to_js_primitive_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<1, DeoptimizeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_deoptimize_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_deoptimize_parameters(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_4(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_deoptimize_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_deoptimize_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, DoubleArrayMinMaxOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_double_array_min_max_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_double_array_min_max_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_double_array_min_max_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_double_array_min_max_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_double_array_min_max_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, ExternConvertAnyOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_extern_convert_any_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_bool(
            mapper.map(self.input(0).base),
            *get_mut_bool_0_bool(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_extern_convert_any_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_extern_convert_any_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, FloatIsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_float_is_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_float_representation_numeric_kind(
            mapper.map(self.input(0).base),
            *get_mut_numeric_kind_0(options.p()),
            *get_mut_numeric_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_float_is_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_float_is_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, FloatUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_float_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_float_representation_float_unary_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_float_unary_op_kind_0(options.p()),
            *get_mut_float_unary_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_float_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_float_unary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, GlobalGetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_global_get_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_wasm_global(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_4(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_global_get_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_global_get_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, IsNullOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_is_null_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_value_type(
            mapper.map(self.input(0).base),
            *get_mut_value_type(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_is_null_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_is_null_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, IsRootConstantOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_is_root_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_root_index(
            mapper.map(self.input(0).base),
            *get_mut_root_index(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_is_root_constant_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_is_root_constant_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, LoadExternalPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_load_external_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_external_pointer_tag_range(
            mapper.map(self.input(0).base),
            *get_mut_external_pointer_tag_range(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_load_external_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_load_external_pointer_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, LoadMessageOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_load_message_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_2(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_load_message_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_load_message_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, NewArgumentsElementsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_new_arguments_elements_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_i32(
            mapper.map(self.input(0).base),
            *get_mut_create_arguments_type_0(options.p()),
            *get_mut_create_arguments_type_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_new_arguments_elements_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_new_arguments_elements_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, NewArrayOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_new_array_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_allocation_type(
            mapper.map(self.input(0).base),
            *get_mut_new_array_op_kind_0(options.p()),
            *get_mut_new_array_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_new_array_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_new_array_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ObjectIsNumericValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_object_is_numeric_value_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_float_representation_numeric_kind_2(
            mapper.map(self.input(0).base),
            *get_mut_numeric_kind_0(options.p()),
            *get_mut_numeric_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_object_is_numeric_value_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_object_is_numeric_value_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, ObjectIsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_object_is_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_input_assumptions_object_is_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_object_is_op_kind_0(options.p()),
            *get_mut_object_is_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_object_is_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_object_is_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, OverflowCheckedUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_overflow_checked_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_word_representation_overflow_checked_unary_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_overflow_checked_unary_op_kind_0(options.p()),
            *get_mut_overflow_checked_unary_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_overflow_checked_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_overflow_checked_unary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, PrepareForLoopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_prepare_for_loop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_feedback_source(
            mapper.map(self.input(0).base),
            *get_mut_feedback_source(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_prepare_for_loop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_prepare_for_loop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, RetainOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_retain_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_3(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_retain_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_retain_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, RttCanonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_rtt_canon_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_module_type_index(
            mapper.map(self.input(0).base),
            *get_mut_module_type_index(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_rtt_canon_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_rtt_canon_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, SetContinuationPreservedEmbedderDataOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_set_continuation_preserved_embedder_data_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_4(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_set_continuation_preserved_embedder_data_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_set_continuation_preserved_embedder_data_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, SetStackPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_set_stack_pointer_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_5(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_set_stack_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_set_stack_pointer_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, Simd128ExtractLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_extract_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_u8_simd128_extract_lane_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd128_extract_lane_op_kind_0(options.p()),
            *get_mut_simd128_extract_lane_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_extract_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd128_extract_lane_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, Simd128ReduceOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_reduce_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_reduce_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd128_reduce_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_reduce_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd128_reduce_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd128SplatOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_splat_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_splat_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd128_splat_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_splat_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd128_splat_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd128TestOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_test_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_test_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd128_test_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_test_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd128_test_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd128UnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd128_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd128_unary_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd128_unary_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd128_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd128_unary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256Extract128LaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_u8(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_5(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd256_extract128_lane_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256PermqOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_permq_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_u8_2(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_5(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_permq_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd256_permq_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256ShufdOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_shufd_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_u8_3(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_5(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_shufd_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd256_shufd_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256SplatOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_splat_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd256_splat_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd256_splat_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_splat_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd256_splat_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, Simd256UnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_simd256_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_simd256_unary_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_simd256_unary_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_simd256_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_simd256_unary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, StackPointerGreaterThanOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_stack_pointer_greater_than_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_stack_check_kind(
            mapper.map(self.input(0).base),
            *get_mut_stack_check_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_stack_pointer_greater_than_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_stack_pointer_greater_than_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, StaticAssertOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_static_assert_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_str(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_4(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_static_assert_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_static_assert_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, StringAsWtf16Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_as_wtf16_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_6(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_string_as_wtf16_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_as_wtf16_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, StringLengthOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_length_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_7(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_string_length_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_length_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, StringPrepareForGetCodeUnitOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_prepare_for_get_code_unit_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_args_stack_bottom_op_index_8(mapper.map(self.input(0).base))
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_string_prepare_for_get_code_unit_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_prepare_for_get_code_unit_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<1, TaggedBitcastOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_tagged_bitcast_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_tagged_bitcast_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<1, TransitionElementsKindOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_transition_elements_kind_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_elements_transition(
            mapper.map(self.input(0).base),
            *get_mut_elements_transition(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_transition_elements_kind_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_transition_elements_kind_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, TruncateJSPrimitiveToUntaggedOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_truncate_js_primitive_to_untagged_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_input_assumptions_untagged_kind_2(
            mapper.map(self.input(0).base),
            *get_mut_untagged_kind_0_2(options.p()),
            *get_mut_untagged_kind_1_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_truncate_js_primitive_to_untagged_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_truncate_js_primitive_to_untagged_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, TryChangeOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_try_change_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_float_representation(
            mapper.map(self.input(0).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_try_change_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_try_change_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<1, TypedArrayLengthOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_typed_array_length_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_elements_kind(
            mapper.map(self.input(0).base),
            *get_mut_elements_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_typed_array_length_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_typed_array_length_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, WasmAllocateStructOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_wasm_allocate_struct_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_module_type_index(
            mapper.map(self.input(0).base),
            *get_mut_struct_type_0(options.p()),
            *get_mut_struct_type_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_wasm_allocate_struct_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_wasm_allocate_struct_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<1, WasmRefFuncOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_wasm_ref_func_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_u32(
            mapper.map(self.input(0).base),
            *get_mut_tuple_ref_3(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_wasm_ref_func_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_wasm_ref_func_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, WasmTypeAnnotationOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_wasm_type_annotation_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_value_type_2(
            mapper.map(self.input(0).base),
            *get_mut_value_type(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_wasm_type_annotation_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_wasm_type_annotation_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, WordUnaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_1_assemble_output_graph_word_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_1,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_word_representation_word_unary_op_kind(
            mapper.map(self.input(0).base),
            *get_mut_word_unary_op_kind_0(options.p()),
            *get_mut_word_unary_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_1_assemble_output_graph_word_unary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_1_assemble_output_graph_word_unary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, ArrayGetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_array_get_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_atomic_memory_order(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0_tuple(options.p()),
            *get_mut_1_tuple(options.p()),
            *get_mut_2_tuple(options.p()),
            *get_mut_3_tuple(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_array_get_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_array_get_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<2, BigIntComparisonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_bigint_comparison_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_bigint_comparison_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_bigint_comparison_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bigint_comparison_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_bigint_comparison_closure_graph_emitter(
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
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerGraphEmitterBranchEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> V<Float64> {
        fn_.call_with_2_args_graph_emitter_machine_optimization_reducer(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_dead_code_elimination_reducer(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_machine_optimization_reducer(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomMachineOptimizationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> V<Float64> {
        fn_.call_with_2_args_stack_bottom_machine_optimization_reducer(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bitcast_word32_pair_to_float64_closure_reducer_base(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureGraphEmitterBranchEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerGraphEmitterBranchEliminationReducer>,
    ) -> V<Float64> {
        self.explode_impl_bitcast_word32_pair_to_float64_op_reducer_base(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bitcast_word32_pair_to_float64_closure_graph_emitter_dead_code_elimination_reducer(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_dead_code_elimination_reducer(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_bitcast_word32_pair_to_float64_closure_graph_emitter_machine_optimization_reducer(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomMachineOptimizationReducer>,
    ) -> V<Float64> {
        self.explode_impl_bitcast_word32_pair_to_float64_op_graph_emitter_machine_optimization_reducer(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, ChangeOrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_change_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_check_for_minus_zero_mode(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_change_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_change_or_deopt_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<2, CheckHomomorphicOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_check_homomorphic_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_7_args_assembler_bool(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0_5(options.p()),
            *get_mut_1_5(options.p()),
            *get_mut_2_5(options.p()),
            *get_mut_3_2(options.p()),
            *get_mut_4_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_check_homomorphic_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_check_homomorphic_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<2, CheckedClosureOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_checked_closure_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_feedback_cell(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_handle(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_checked_closure_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_checked_closure_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, ConvertJSPrimitiveToUntaggedOrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_check_for_minus_zero_mode(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0_tuple(options.p()),
            *get_mut_1_tuple(options.p()),
            *get_mut_2_tuple(options.p()),
            *get_mut_3_tuple(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_convert_js_primitive_to_untagged_or_deopt_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_convert_word_to_smi_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_input_interpretation_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_convert_word_to_smi_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_convert_word_to_smi_or_deopt_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<2, DeoptimizeIfOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_deoptimize_if_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_deoptimize_parameters(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_bool_0_deoptimize_parameters(options.p()),
            *get_mut_bool_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_deoptimize_if_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_deoptimize_if_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, EnsureWritableFastElementsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_ensure_writable_fast_elements_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_2(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_ensure_writable_fast_elements_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_ensure_writable_fast_elements_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, FindOrderedHashEntryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_find_ordered_hash_entry_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_find_ordered_hash_entry_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_find_ordered_hash_entry_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_find_ordered_hash_entry_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_find_ordered_hash_entry_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Float64SameValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_float64_same_value_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_3(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_float64_same_value_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_float64_same_value_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, FloatBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_float_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_float_representation(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_float_binop_op_kind_0(options.p()),
            *get_mut_float_binop_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_float_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_float_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, GlobalSetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_global_set_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_wasm_global(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_tuple_ref_4(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_global_set_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_global_set_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, LoadFieldByIndexOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_load_field_by_index_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_4(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_load_field_by_index_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_load_field_by_index_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, LoadStackArgumentOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_load_stack_argument_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_5(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_load_stack_argument_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_load_stack_argument_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, LoadTrustedPointerOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_load_trusted_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_trusted_pointer_tag_range(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_load_trusted_pointer_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_load_trusted_pointer_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<2, OverflowCheckedBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_overflow_checked_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_overflow_checked_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_overflow_checked_binop_op_kind_0(options.p()),
            *get_mut_overflow_checked_binop_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_overflow_checked_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_overflow_checked_binop_closure_graph_emitter(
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
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_6(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_process_wasm_argument_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_process_wasm_argument_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, SameValueOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_same_value_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_same_value_op_mode(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_same_value_op_mode(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_same_value_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_same_value_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, ShiftOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_shift_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_shift_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_shift_op_kind_0(options.p()),
            *get_mut_shift_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_shift_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_shift_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_simd128_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd128_binop_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd128LoadPairDeinterleaveOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_load_pair_deinterleave_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_simd128_load_pair_deinterleave_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_load_op_kind_0(options.p()),
            *get_mut_load_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_load_pair_deinterleave_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_load_pair_deinterleave_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128LoadTransformOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_load_transform_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_transform_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_load_transform_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_load_transform_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128MoveLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_move_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_u8(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_move_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_move_lane_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128ReplaceLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_replace_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_u8(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd128_replace_lane_op_kind_0(options.p()),
            *get_mut_simd128_replace_lane_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_replace_lane_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_replace_lane_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd128ShiftOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_shift_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_simd128_shift_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd128_shift_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_shift_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_shift_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd128ShuffleOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd128_shuffle_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_u8_array(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd128_shuffle_op_kind_0(options.p()),
            *get_mut_simd128_shuffle_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd128_shuffle_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd128_shuffle_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd256BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_simd256_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd256_binop_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd256_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd256LoadTransformOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_load_transform_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_transform_kind_2(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_load_transform_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd256_load_transform_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<2, Simd256ShiftOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_shift_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_simd256_shift_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd256_shift_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_shift_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd256_shift_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd256ShufpsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_shufps_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_u8_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_tuple_ref_5(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_shufps_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd256_shufps_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, Simd256UnpackOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_simd256_unpack_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_simd256_unpack_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_simd256_unpack_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd256_unpack_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_simd256_unpack_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, SimdPack128To256Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_simd_pack128_to256_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_7(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_simd_pack128_to256_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_simd_pack128_to256_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, StoreMessageOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_store_message_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_8(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_store_message_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_store_message_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, StringAtOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_string_at_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_string_at_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_string_at_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_at_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_string_at_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, StringComparisonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_string_comparison_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_string_comparison_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_string_comparison_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_comparison_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_string_comparison_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, StringFromCodePointAtOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_from_code_point_at_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_9(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_from_code_point_at_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_from_code_point_at_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, StringOrOddballStrictEqualOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_or_oddball_strict_equal_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_10(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_string_or_oddball_strict_equal_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_or_oddball_strict_equal_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, TruncateJSPrimitiveToWord32OrDeoptOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_feedback_source(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_js_primitive_kind_0(options.p()),
            *get_mut_js_primitive_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_truncate_js_primitive_to_word32_or_deopt_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<2, WasmAllocateArrayOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_wasm_allocate_array_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_array_type(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_tuple_ref_4(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_wasm_allocate_array_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_wasm_allocate_array_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, WeakCollectionGetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_weak_collection_get_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_11(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_weak_collection_get_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_weak_collection_get_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<2, Word64MulWideOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_word64_mul_wide_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_word64_mul_wide_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_word64_mul_wide_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_word64_mul_wide_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_word64_mul_wide_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<2, WordBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_assemble_output_graph_word_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_word_representation_word_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            *get_mut_word_binop_op_kind_0(options.p()),
            *get_mut_word_binop_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_2_assemble_output_graph_word_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_2_assemble_output_graph_word_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_2<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, ArraySetOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_array_set_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_8_args_assembler_shared_flag(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_0_5(options.p()),
            *get_mut_1_5(options.p()),
            *get_mut_2_5(options.p()),
            *get_mut_3_2(options.p()),
            *get_mut_4_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_array_set_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_array_set_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<3, BigIntBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_bigint_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_bigint_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_bigint_binop_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_bigint_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_bigint_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, CheckEqualsInternalizedStringOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_check_equals_internalized_string_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_check_equals_internalized_string_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_check_equals_internalized_string_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, ConvertJSPrimitiveToObjectOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_convert_js_primitive_to_object_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_convert_receiver_mode(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_convert_receiver_mode(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_convert_js_primitive_to_object_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_convert_js_primitive_to_object_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, GenericUnopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_generic_unop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_generic_unop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_generic_unop_op_kind_0(options.p()),
            *get_mut_generic_unop_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_generic_unop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_generic_unop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, MemoryCopyOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_memory_copy_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_2(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_memory_copy_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_memory_copy_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, MemoryFillOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_memory_fill_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_3(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_memory_fill_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_memory_fill_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, NewConsStringOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_new_cons_string_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_4(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_new_cons_string_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_new_cons_string_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, SelectOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_select_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_branch_hint(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_select_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_select_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<3, Simd128LaneMemoryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_simd128_lane_memory_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_8_args_assembler_load_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_0_5(options.p()),
            *get_mut_1_5(options.p()),
            *get_mut_2_5(options.p()),
            *get_mut_3_2(options.p()),
            *get_mut_4_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_simd128_lane_memory_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_simd128_lane_memory_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<3, Simd128TernaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_simd128_ternary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_simd128_ternary_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_simd128_ternary_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_simd128_ternary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_simd128_ternary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, Simd256TernaryOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_simd256_ternary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_simd256_ternary_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_simd256_ternary_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_simd256_ternary_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_simd256_ternary_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, StringConcatOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_concat_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_5(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_concat_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_concat_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringIndexOfOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_index_of_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_6(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_index_of_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_index_of_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringSliceOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_slice_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_7(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_slice_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_slice_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringSubstringOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_string_substring_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_8(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_substring_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_string_substring_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, StringToCaseIntlOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_string_to_case_intl_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_string_to_case_intl_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_string_to_case_intl_op_kind_0(options.p()),
            *get_mut_string_to_case_intl_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_string_to_case_intl_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_string_to_case_intl_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, ToNumberOrNumericOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_to_number_or_numeric_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_object_conversion(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_object_conversion_0(options.p()),
            *get_mut_object_conversion_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_to_number_or_numeric_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_to_number_or_numeric_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_2<usize>),
        )
    }
}

impl FixedArityOperationT<3, TransitionAndStoreArrayElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_transition_and_store_array_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_3<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_map(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_0(options.p()),
            *get_mut_1(options.p()),
            *get_mut_2_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_transition_and_store_array_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_transition_and_store_array_element_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_3<usize>),
        )
    }
}

impl FixedArityOperationT<3, TransitionElementsKindOrCheckMapOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_transition_elements_kind_or_check_map_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_elements_transition_with_multiple_sources(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_elements_transition_with_multiple_sources(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_transition_elements_kind_or_check_map_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_transition_elements_kind_or_check_map_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<3, Word64Add3Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_word64_add3_op_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_op_index_9(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_word64_add3_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_word64_add3_op_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence<usize>),
        )
    }
}

impl FixedArityOperationT<3, WordBinopDeoptOnOverflowOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_3_assemble_output_graph_word_binop_deopt_on_overflow_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_3<usize>,
        p4: integer_sequence_4<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_7_args_assembler_feedback_source(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            *get_mut_0_tuple(options.p()),
            *get_mut_1_tuple(options.p()),
            *get_mut_2_tuple(options.p()),
            *get_mut_3_tuple(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_3_assemble_output_graph_word_binop_deopt_on_overflow_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_3_assemble_output_graph_word_binop_deopt_on_overflow_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_3<usize>),
            rt::zeroed!(integer_sequence_4<usize>),
        )
    }
}

impl FixedArityOperationT<4, GenericBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_generic_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_generic_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            *get_mut_generic_binop_op_kind_0(options.p()),
            *get_mut_generic_binop_op_kind_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_generic_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_4_assemble_output_graph_generic_binop_closure_graph_emitter(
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
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_op_index_external_array_type(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            *get_mut_tuple_ref_3(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_load_data_view_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_4_assemble_output_graph_load_data_view_element_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<4, LoadDictionaryFieldOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_load_dictionary_field_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_5<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_9_args_assembler_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            *get_mut_0_5(options.p()),
            *get_mut_1_5(options.p()),
            *get_mut_2_5(options.p()),
            *get_mut_3_2(options.p()),
            *get_mut_4_2(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_load_dictionary_field_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_4_assemble_output_graph_load_dictionary_field_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_5<usize>),
        )
    }
}

impl FixedArityOperationT<4, LoadTypedElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_load_typed_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_op_index_external_array_type_2(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            *get_mut_tuple_ref_3(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_load_typed_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_4_assemble_output_graph_load_typed_element_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<4, Word32PairBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_word32_pair_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_op_index_word32_pair_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            *get_mut_word32_pair_binop_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_word32_pair_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_4_assemble_output_graph_word32_pair_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<4, Word64AddSub128BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_5_args_assembler_op_index_word64_add_sub128_binop_op_kind(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            *get_mut_word64_add_sub128_binop_op_kind(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_4_assemble_output_graph_word64_add_sub128_binop_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<5, MaybeGrowFastElementsOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_5_assemble_output_graph_maybe_grow_fast_elements_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_5<usize>,
        p4: integer_sequence_2<usize>,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_7_args_assembler_grow_fast_elements_mode(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            mapper.map(self.input(4).base),
            *get_mut_grow_fast_elements_mode_0(options.p()),
            *get_mut_grow_fast_elements_mode_1(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_5_assemble_output_graph_maybe_grow_fast_elements_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_5_assemble_output_graph_maybe_grow_fast_elements_closure_graph_emitter(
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
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_5<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            mapper.map(self.input(4).base),
            *get_mut_tuple_ref_3(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_5_assemble_output_graph_store_data_view_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_5_assemble_output_graph_store_data_view_element_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_5<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<5, StoreTypedElementOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_5_assemble_output_graph_store_typed_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_5<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_6_args_assembler_op_index_2(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            mapper.map(self.input(4).base),
            *get_mut_tuple_ref_3(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_5_assemble_output_graph_store_typed_element_closure_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_5_assemble_output_graph_store_typed_element_closure_graph_emitter(
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_5<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<6, StringLocaleCompareIntlOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_6_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
        p3: integer_sequence_6,
        p4: integer_sequence_1,
    ) -> OpIndex {
        let mut options = self.derived_this().options();
        fn_.call_with_7_args_assembler_op_index(
            mapper.map(self.input(0).base),
            mapper.map(self.input(1).base),
            mapper.map(self.input(2).base),
            mapper.map(self.input(3).base),
            mapper.map(self.input(4).base),
            mapper.map(self.input(5).base),
            *get_mut_lazy_deopt_on_throw(options.p()),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_6_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        self.explode_impl_6_graph_emitter(fn_, mapper, rt::zeroed!(integer_sequence_6), rt::zeroed!(integer_sequence_1))
    }
}

impl LoadOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_7_args_assembler_i32(
            mapper.map(self.base()),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.index()),
            self.kind,
            self.loaded_rep,
            self.result_rep,
            self.offset,
            self.element_size_log2,
        )
    }
}

impl AtomicRMWOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_9_args_assembler_optional_op_index(
            mapper.map(self.base().base),
            mapper.map(self.index().base),
            mapper.map(self.value()),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.expected()),
            self.bin_op,
            self.in_out_rep,
            self.memory_rep,
            self.memory_access_kind,
            self.base_rep,
        )
    }
}

impl AtomicWord32PairOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_8_args_assembler_optional_op_index(
            mapper.map(self.base().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.index().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.value_low().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.value_high().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.expected_low().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.expected_high().base),
            self.kind,
            self.offset,
        )
    }
}

impl StoreOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_11_args_stack_bottom(
            mapper.map(self.base()),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.index()),
            mapper.map(self.value()),
            self.kind,
            self.stored_rep,
            self.write_barrier,
            self.memory_order(),
            self.offset,
            self.element_size_log2,
            self.maybe_initializing_or_transitioning,
            self.trusted_pointer_tag(),
        )
    }
}

impl JSStackCheckOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_js_stack_check_op_kind(
            mapper.map(self.native_context().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.kind,
        )
    }
}

impl TrapIfOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter_dead_code_elimination_reducer(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_trap_id_bool(
            mapper.map(self.condition().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.negated,
            self.trap_id,
        )
    }

    #[inline(always)]
    pub unsafe fn explode_graph_emitter_machine_optimization_reducer(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomMachineOptimizationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomMachineOptimizationReducer>,
    ) -> V<None_> {
        fn_.call_with_4_args_assembler_machine_optimization_reducer(
            mapper.map(self.condition().base),
            mapper.map_optional_op_index::<AssemblerMachineOptimizationReducer>(self.frame_state().base),
            self.negated,
            self.trap_id,
        )
    }
}

impl WasmTrapOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_trap_id(
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.trap_id,
        )
    }
}

impl TailCallOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        let mapped_callee = mapper.map(self.callee());
        rt::object!(SmallVector<OpIndex, 16>, mut mapped_arguments = mapper.map_vector::<16, AssemblerDeadCodeEliminationReducer>(self.arguments()));
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_ts_call_descriptor(
            mapped_callee,
            vector_of::<_, _, SmallVector<OpIndex, 16>>(mapped_arguments.p()),
            self.descriptor,
        )
    }
}

impl ReturnOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        let mapped_pop_count = mapper.map(self.pop_count().base);
        rt::object!(SmallVector<OpIndex, 4>, mut mapped_return_values = mapper.map_vector::<4, AssemblerDeadCodeEliminationReducer>(self.return_values()));
        fn_.call_with_2_args_stack_bottom_dead_code_elimination_reducer_op_index_vector(
            mapped_pop_count,
            vector_of::<_, _, SmallVector<OpIndex, 4>>(mapped_return_values.p()),
        )
    }
}

impl MakeTupleOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        rt::object!(SmallVector<OpIndex, 4>, mut mapped_inputs = mapper.map_vector::<4, AssemblerDeadCodeEliminationReducer>(self.inputs_make_tuple_op()));
        fn_.call_with_args_stack_bottom_op_index_vector(vector_of::<_, _, SmallVector<OpIndex, 4>>(mapped_inputs.p()))
    }
}

impl DebugPrintOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_register_representation_optional_op_index(
            mapper.map(self.value()),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.label().base),
            self.rep,
        )
    }
}

impl CompareMapsOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_map_ref(
            mapper.map(self.heap_object().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.map().base),
            self.maps,
        )
    }
}

impl CheckMapsOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_6_args_assembler_check_maps_flags(
            mapper.map(self.heap_object().base),
            mapper.map(self.frame_state().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.map().base),
            self.maps,
            self.flags,
            self.feedback,
        )
    }
}

impl FastApiCallOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        let mapped_frame_state = V::<LazyFrameState>::from_op_index(mapper.map(self.frame_state().base));
        let mapped_data_argument = mapper.map(self.data_argument().base);
        let mapped_context = V::<Context>::from_op_index(mapper.map(self.context().base));
        rt::object!(SmallVector<OpIndex, 8>, mut mapped_arguments = mapper.map_vector::<8, AssemblerDeadCodeEliminationReducer>(self.arguments()));
        fn_.call_with_6_args_assembler_fast_api_call_parameters(
            mapped_frame_state,
            mapped_data_argument,
            mapped_context,
            vector_of::<_, _, SmallVector<OpIndex, 8>>(mapped_arguments.p()),
            self.parameters,
            self.out_reps,
        )
    }
}

impl AssertNotNullOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_trap_id_value_type(
            mapper.map(self.object().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.type_,
            self.trap_id,
        )
    }
}

impl WasmTypeCheckOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_3_args_assembler_dead_code_elimination_reducer_wasm_type_check_config(
            mapper.map(self.object().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.rtt().base),
            self.config,
        )
    }
}

impl WasmTypeCastOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_wasm_type_check_config(
            mapper.map(self.object().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.rtt().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.config,
        )
    }
}

impl StructGetOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_8_args_assembler_i32(
            mapper.map(self.object().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.type_,
            self.type_index,
            self.field_index,
            self.is_signed,
            self.null_check,
            self.memory_order,
        )
    }
}

impl StructSetOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_10_args_stack_bottom(
            mapper.map(self.object().base),
            mapper.map(self.value().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.type_,
            self.type_index,
            self.field_index,
            self.null_check(),
            self.memory_order,
            self.write_barrier,
            self.kind(),
        )
    }
}

impl StructAtomicRMWOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_9_args_assembler_bin_op(
            mapper.map(self.object().base),
            mapper.map(self.value().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.expected()),
            self.bin_op,
            self.type_,
            self.type_index,
            self.field_index,
            self.null_check,
            self.memory_order,
        )
    }
}

impl ArrayAtomicRMWOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_8_args_assembler_bin_op(
            mapper.map(self.array().base),
            mapper.map(self.index().base),
            mapper.map(self.value().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.expected().base),
            self.bin_op,
            self.element_type,
            self.is_shared,
            self.memory_order,
        )
    }
}

impl ArrayLengthOp {
    #[inline(always)]
    pub unsafe fn explode_graph_emitter(
        &self,
        fn_: AssembleOutputGraphToNumberOrNumericClosureStackBottomDeadCodeEliminationReducer,
        mapper: Ptr<OutputGraphAssemblerStackBottomDeadCodeEliminationReducer>,
    ) -> OpIndex {
        fn_.call_with_4_args_assembler_dead_code_elimination_reducer_shared_flag(
            mapper.map(self.array().base),
            mapper.map_optional_op_index::<AssemblerDeadCodeEliminationReducer>(self.frame_state().base),
            self.null_check,
            self.shared_base,
        )
    }
}
