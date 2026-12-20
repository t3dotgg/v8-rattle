// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::absl::log::internal::check_op::check_gt_impl;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::str_format;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::json::value::Value;
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::VariantElementOfImplCorpusTypeI8;
use crate::lib::vector::{VectorFuzzBinopOpAllocator, VectorStringAllocator, VectorU16Allocator, VectorWasmType, vector};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::resource_exhausted_error;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{IndirectDomain, OwningDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplEdgeSpec,
    AggregateOfImplFieldTypeAggregateOfImpl, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplFn,
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32ArbitraryImplBool, AggregateOfImplI32ArbitraryImplI32,
    AggregateOfImplI32InRangeImpl, AggregateOfImplI32SetAssociativeContainerOfImpl,
    AggregateOfImplI32VectorSequenceContainerOfImpl, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplPatternNodeU16, AggregateOfImplPatternNodeU8, AggregateOfImplRecursionGroup,
    AggregateOfImplSimd128ArrayAggregateOfImpl, AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplSourceModuleSpec,
    AggregateOfImplStringArbitraryImplStringPair, AggregateOfImplStringArbitraryImplStringTuple,
    AggregateOfImplStringSequenceContainerOfImpl, AggregateOfImplSubType, AggregateOfImplThenSettleKind,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8InRangeImpl, AggregateOfImplValType, AggregateOfImplValueType,
    AggregateOfImplWasmOpcode, AggregateOfImplWasmOpcodeBool, AggregateOfImplWasmOpcodeFuzzBinopOp,
    AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcode,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl, AggregateOfImplWrapperKind,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImplI32, SequenceContainerOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplFuzzBinopOp, SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
    SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::UntypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplArbitraryBinopStructureClosure, MapImplBool, MapImplF64, MapImplFlag, MapImplI32,
    MapImplNullability, MapImplNumType, MapImplNumTypeVariant, MapImplStringBasicString, MapImplStringMap, MapImplU32,
    MapImplU8, MapImplValue, MapImplValueVector, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplFn, OneOfImplFuzzExtMulPairwiseTree, OneOfImplI32,
    OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU16, OneOfImplU32, OneOfImplU8, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    get_type_name, get_type_name_arbitrary_binop_structure_closure, get_type_name_arbitrary_bytes_closure,
    get_type_name_arbitrary_flags_closure, get_type_name_arbitrary_float32_closure,
    get_type_name_arbitrary_json_primitive_closure, get_type_name_arbitrary_json_primitive_closure_2,
    get_type_name_arbitrary_json_primitive_closure_3, get_type_name_arbitrary_simd_closure,
    get_type_name_array_type_aggregate_of_impl, get_type_name_bool_arbitrary_impl, get_type_name_bool_element_of_impl,
    get_type_name_constructor_of_closure_map_impl, get_type_name_constructor_of_closure_map_impl_2,
    get_type_name_constructor_of_closure_map_impl_3, get_type_name_constructor_of_closure_map_impl_4,
    get_type_name_constructor_of_closure_map_impl_5, get_type_name_constructor_of_closure_map_impl_one_of_impl,
    get_type_name_default_export_kind_element_of_impl, get_type_name_driver_action_kind_element_of_impl,
    get_type_name_driver_action_spec_aggregate_of_impl,
    get_type_name_driver_action_spec_vector_sequence_container_of_impl, get_type_name_edge_kind_element_of_impl,
    get_type_name_edge_spec_aggregate_of_impl, get_type_name_edge_spec_vector_sequence_container_of_impl,
    get_type_name_ext_mul_pairwise_tree_closure, get_type_name_f64, get_type_name_field_type_aggregate_of_impl,
    get_type_name_field_type_vector_sequence_container_of_impl, get_type_name_flag_bit_flag_combination_of_impl,
    get_type_name_flag_bit_flag_combination_of_impl_one_of_impl, get_type_name_flags_domain,
    get_type_name_flags_filter_impl, get_type_name_float32, get_type_name_fn, get_type_name_fn_2, get_type_name_fn_3,
    get_type_name_function_type_aggregate_of_impl, get_type_name_function_type_variant_variant_of_impl,
    get_type_name_fuzz_binop_op_domain, get_type_name_fuzz_binop_op_vector_domain,
    get_type_name_fuzz_binop_op_vector_filter_impl, get_type_name_fuzz_binop_op_vector_sequence_container_of_impl,
    get_type_name_fuzz_ext_mul_pairwise_tree_domain, get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl,
    get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl_one_of_impl, get_type_name_generic_kind_element_of_impl,
    get_type_name_generic_kind_variant_variant_of_impl, get_type_name_i32_arbitrary_impl,
    get_type_name_i32_array_aggregate_of_impl, get_type_name_i32_element_of_impl,
    get_type_name_i32_element_of_impl_one_of_impl, get_type_name_i32_in_range_impl,
    get_type_name_i32_set_associative_container_of_impl, get_type_name_i32_set_tuple_aggregate_of_impl,
    get_type_name_i32_tuple_aggregate_of_impl, get_type_name_i32_tuple_aggregate_of_impl_2,
    get_type_name_i32_tuple_aggregate_of_impl_3, get_type_name_i32_vector_sequence_container_of_impl,
    get_type_name_i32_vector_tuple_aggregate_of_impl, get_type_name_i8_arbitrary_impl,
    get_type_name_i8_element_of_impl, get_type_name_i8_in_range_impl, get_type_name_i8_in_range_impl_one_of_impl,
    get_type_name_in_regexp_impl, get_type_name_module_aggregate_of_impl, get_type_name_module_domain,
    get_type_name_module_graph_spec_aggregate_of_impl, get_type_name_module_graph_spec_tuple_aggregate_of_impl,
    get_type_name_module_vector_sequence_container_of_impl, get_type_name_module_vector_tuple_aggregate_of_impl,
    get_type_name_nullability_element_of_impl, get_type_name_num_type_aggregate_of_impl,
    get_type_name_num_type_variant_variant_of_impl, get_type_name_op_kind_element_of_impl, get_type_name_pattern_node,
    get_type_name_recursion_group_aggregate_of_impl, get_type_name_recursion_group_aggregate_of_impl_one_of_impl,
    get_type_name_recursion_group_vector_sequence_container_of_impl, get_type_name_shared_flag,
    get_type_name_simd128_array_aggregate_of_impl, get_type_name_simd128_array_aggregate_of_impl_2,
    get_type_name_simd128_array_aggregate_of_impl_3, get_type_name_simd128_array_tuple_aggregate_of_impl,
    get_type_name_simd128_domain, get_type_name_source_module_spec_aggregate_of_impl,
    get_type_name_source_module_spec_vector_sequence_container_of_impl, get_type_name_stmt_spec_aggregate_of_impl,
    get_type_name_stmt_spec_vector_sequence_container_of_impl, get_type_name_string_map_associative_container_of_impl,
    get_type_name_string_pair_aggregate_of_impl, get_type_name_string_sequence_container_of_impl,
    get_type_name_string_sequence_container_of_impl_2, get_type_name_string_tuple_aggregate_of_impl,
    get_type_name_string_tuple_aggregate_of_impl_2, get_type_name_string_tuple_aggregate_of_impl_3,
    get_type_name_string_tuple_aggregate_of_impl_4, get_type_name_string_tuple_aggregate_of_impl_5,
    get_type_name_struct_type_aggregate_of_impl, get_type_name_sub_type_vector_sequence_container_of_impl,
    get_type_name_synthetic_module_kind_element_of_impl,
    get_type_name_synthetic_module_kind_vector_sequence_container_of_impl,
    get_type_name_then_export_spec_aggregate_of_impl, get_type_name_then_settle_kind_element_of_impl,
    get_type_name_u16_arbitrary_impl, get_type_name_u16_vector_domain, get_type_name_u16_vector_element_of_impl,
    get_type_name_u16_vector_element_of_impl_one_of_impl, get_type_name_u16_vector_sequence_container_of_impl,
    get_type_name_u16_vector_sequence_container_of_impl_2, get_type_name_u16_vector_sequence_container_of_impl_3,
    get_type_name_u32_arbitrary_impl, get_type_name_u32_element_of_impl, get_type_name_u32_element_of_impl_one_of_impl,
    get_type_name_u32_in_range_impl, get_type_name_u8_arbitrary_impl, get_type_name_u8_array_aggregate_of_impl,
    get_type_name_u8_in_range_impl, get_type_name_u8_vector_domain, get_type_name_u8_vector_element_of_impl,
    get_type_name_u8_vector_element_of_impl_one_of_impl, get_type_name_u8_vector_sequence_container_of_impl,
    get_type_name_u8_vector_sequence_container_of_impl_2, get_type_name_u8_vector_sequence_container_of_impl_3,
    get_type_name_untyped_domain_concept, get_type_name_val_type_vector_sequence_container_of_impl,
    get_type_name_value_domain, get_type_name_value_domain_one_of_impl, get_type_name_value_domain_one_of_impl_2,
    get_type_name_value_element_of_impl, get_type_name_value_indirect_domain, get_type_name_value_owning_domain,
    get_type_name_value_type_element_of_impl, get_type_name_value_vector_sequence_container_of_impl,
    get_type_name_wasm_opcode_element_of_impl, get_type_name_wasm_opcode_tuple_aggregate_of_impl,
    get_type_name_wasm_opcode_tuple_aggregate_of_impl_2, get_type_name_wasm_opcode_tuple_aggregate_of_impl_3,
    get_type_name_wasm_opcode_tuple_aggregate_of_impl_4, get_type_name_wasm_opcode_tuple_aggregate_of_impl_5,
    get_type_name_wasm_opcode_tuple_aggregate_of_impl_6, get_type_name_wrapper_kind_element_of_impl,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalState {
    /// The maximum node depth during domain initialization and mutation.
    pub depth_budget: i32,
    /// The maximum number of added nodes during domain initialization.
    pub init_budget: i32,
    pub status: Status,
    pub error_trace: VectorStringAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext<DomainType> {
    pub state: *mut TraversalState,
    pub enter_ok: bool,
    pub entered: bool,
    pub _of: std::marker::PhantomData<DomainType>,
}

pub type TraversalContextString =
    TraversalContext<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>;

pub type TraversalContextBool = TraversalContext<ElementOfImpl<bool, VectorBoolAllocator>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContextPassthroughTag<DomainType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<DomainType>,
}

impl<DomainType: Copy> TraversalContext<DomainType> {
    #[inline]
    pub unsafe fn with_state(state: *mut TraversalState, p2: TraversalContextPassthroughTag<DomainType>) -> Self {
        Self { state, enter_ok: false, entered: false, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const TraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            state: TraversalContext::<OtherDomain>::state(other),
            enter_ok: false,
            entered: false,
            _of: std::marker::PhantomData,
        };
        Self::enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: Exit,
    {
        <Self as Exit>::exit(this);
    }

    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state }

    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::new_copy(&raw const (*(*this).state).status);
    }

    #[inline]
    pub unsafe fn enter(this: *mut Self) {
        (*this).entered = true;
        (*this).enter_ok = Status::ok(&raw const (*(*this).state).status);
        loop {
            let absl_log_internal_check_op_result = check_gt_impl(
                (*(*this).state).depth_budget,
                i32::MIN,
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    absl_log_internal_check_op_result,
                );
                rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
            }
        }
        (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_sub(1);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> TraversalContext<SequenceContainerOfImpl<T, U, V, W, X>> {
    #[inline]
    pub unsafe fn is_resource_exhausted(this: *const Self) -> bool {
        (*(*this).state).depth_budget < 0 || (*(*this).state).init_budget < 0
    }
}

impl TraversalContext<SequenceContainerOfImplI8ArbitraryImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_string_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_string_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplI8InRangeImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_string_sequence_container_of_impl_2();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_string_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_sequence_container_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplValue> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_value_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_value_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplI32> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_i32_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_i32_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplU8> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u8_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_u8_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u8_vector_sequence_container_of_impl_2();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_u8_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_vector_sequence_container_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u8_vector_sequence_container_of_impl_3();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_u8_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_vector_sequence_container_of_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplU16> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u16_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_u16_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u16_vector_sequence_container_of_impl_2();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_u16_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_vector_sequence_container_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u16_vector_sequence_container_of_impl_3();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_u16_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_vector_sequence_container_of_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_driver_action_spec_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_driver_action_spec_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_driver_action_spec_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplEdgeSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_edge_spec_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_edge_spec_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_edge_spec_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_source_module_spec_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_source_module_spec_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_source_module_spec_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplStmtSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_stmt_spec_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_stmt_spec_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_stmt_spec_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplSyntheticModuleKind> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_synthetic_module_kind_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_synthetic_module_kind_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_synthetic_module_kind_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplFuzzBinopOp> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_fuzz_binop_op_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_fuzz_binop_op_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_binop_op_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_field_type_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_field_type_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_field_type_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplModule> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_module_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_module_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_module_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_recursion_group_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_recursion_group_vector_sequence_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_recursion_group_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_sub_type_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_sub_type(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_sub_type_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<SequenceContainerOfImplConstructorOfClosureValType> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(basic_string_view<i8, CharTraitsI8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format::<
                                524292,
                                *const basic_string_view<i8, CharTraitsI8>,
                                basic_string_view<i8, CharTraitsI8>,
                            >(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_val_type_vector_sequence_container_of_impl();
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_4.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn exit_val_type(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_val_type_vector_sequence_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Value>> {
    #[inline]
    pub unsafe fn exit_value_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<VectorWasmType>> {
    #[inline]
    pub unsafe fn exit_u8_vector_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_vector_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<VectorU16Allocator>> {
    #[inline]
    pub unsafe fn exit_u16_vector_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_vector_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<VectorFuzzBinopOpAllocator>> {
    #[inline]
    pub unsafe fn exit_fuzz_binop_op_vector_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_binop_op_vector_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<FlagsPropertyHandlerFlags>> {
    #[inline]
    pub unsafe fn exit_flags_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_flags_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Float32>> {
    #[inline]
    pub unsafe fn exit_float32(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(t.p(), get_type_name_float32(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Simd128>> {
    #[inline]
    pub unsafe fn exit_simd128_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_simd128_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<FuzzBinopOp>> {
    #[inline]
    pub unsafe fn exit_fuzz_binop_op_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_binop_op_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn exit_fuzz_ext_mul_pairwise_tree_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_ext_mul_pairwise_tree_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<Domain<Module>> {
    #[inline]
    pub unsafe fn exit_module_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_module_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<IndirectDomain> {
    #[inline]
    pub unsafe fn exit_value_indirect_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_indirect_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OwningDomain> {
    #[inline]
    pub unsafe fn exit_value_owning_domain(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_owning_domain(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplI32ArbitraryImplI32> {
    #[inline]
    pub unsafe fn exit_i32_array_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_array_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplU8InRangeImpl> {
    #[inline]
    pub unsafe fn exit_u8_array_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_array_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn exit_simd128_array_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_simd128_array_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128Domain> {
    #[inline]
    pub unsafe fn exit_simd128_array_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_simd128_array_aggregate_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline]
    pub unsafe fn exit_simd128_array_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_simd128_array_aggregate_of_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplStringArbitraryImplStringPair> {
    #[inline]
    pub unsafe fn exit_string_pair_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_pair_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplI32ArbitraryImplBool> {
    #[inline]
    pub unsafe fn exit_i32_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplI32ArbitraryImpl> {
    #[inline]
    pub unsafe fn exit_i32_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_tuple_aggregate_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplI32InRangeImpl> {
    #[inline]
    pub unsafe fn exit_i32_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_tuple_aggregate_of_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128ArrayAggregateOfImpl> {
    #[inline]
    pub unsafe fn exit_simd128_array_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_simd128_array_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplI32SetAssociativeContainerOfImpl> {
    #[inline]
    pub unsafe fn exit_i32_set_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_set_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplStringSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn exit_string_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplPatternNodeU8> {
    #[inline]
    pub unsafe fn exit_string_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_tuple_aggregate_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplPatternNodeU16> {
    #[inline]
    pub unsafe fn exit_string_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_tuple_aggregate_of_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplStringArbitraryImplStringTuple> {
    #[inline]
    pub unsafe fn exit_string_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_tuple_aggregate_of_impl_4(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplFn> {
    #[inline]
    pub unsafe fn exit_string_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_tuple_aggregate_of_impl_5(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplI32VectorSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn exit_i32_vector_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_vector_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplModule> {
    #[inline]
    pub unsafe fn exit_module_vector_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_module_vector_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplModuleGraphSpec> {
    #[inline]
    pub unsafe fn exit_module_graph_spec_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_module_graph_spec_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeBool> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_tuple_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_tuple_aggregate_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_tuple_aggregate_of_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeFuzzBinopOp> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_tuple_aggregate_of_impl_4(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_tuple_aggregate_of_impl_5(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_tuple_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_tuple_aggregate_of_impl_6(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplDriverActionKind> {
    #[inline]
    pub unsafe fn exit_driver_action_spec_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_driver_action_spec_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn exit_edge_spec_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_edge_spec_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn exit_module_graph_spec_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_module_graph_spec_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplEdgeSpec> {
    #[inline]
    pub unsafe fn exit_source_module_spec_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_source_module_spec_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplWrapperKind> {
    #[inline]
    pub unsafe fn exit_stmt_spec_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_stmt_spec_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplThenSettleKind> {
    #[inline]
    pub unsafe fn exit_then_export_spec(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_then_export_spec_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplFieldTypeAggregateOfImpl> {
    #[inline]
    pub unsafe fn exit_array_type(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_array_type_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn exit_field_type_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_field_type_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplValType> {
    #[inline]
    pub unsafe fn exit_function_type_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_function_type_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn exit_module_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_module_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn exit_num_type_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_num_type_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn exit_recursion_group_aggregate_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_recursion_group_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AggregateOfImplFieldTypeVectorSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn exit_struct_type(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_struct_type_aggregate_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImplBool> {
    #[inline]
    pub unsafe fn exit_bool_arbitrary_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_bool_arbitrary_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<i8>> {
    #[inline]
    pub unsafe fn exit_i8_arbitrary_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i8_arbitrary_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImplF64> {
    #[inline]
    pub unsafe fn exit_f64(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(t.p(), get_type_name_f64(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn exit_i32_arbitrary_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_arbitrary_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<u8>> {
    #[inline]
    pub unsafe fn exit_u8_arbitrary_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_arbitrary_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<u32>> {
    #[inline]
    pub unsafe fn exit_u32_arbitrary_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u32_arbitrary_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ArbitraryImpl<u16>> {
    #[inline]
    pub unsafe fn exit_u16_arbitrary_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_arbitrary_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContextString {
    #[inline]
    pub unsafe fn exit_string_map_associative_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_string_map_associative_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<AssociativeContainerOfImplI32> {
    #[inline]
    pub unsafe fn exit_i32_set_associative_container_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_set_associative_container_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<BitFlagCombinationOfImpl> {
    #[inline]
    pub unsafe fn exit_flag_bit_flag_combination_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_flag_bit_flag_combination_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<Value>> {
    #[inline]
    pub unsafe fn exit_value_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContextBool {
    #[inline]
    pub unsafe fn exit_bool_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_bool_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<i8>> {
    #[inline]
    pub unsafe fn exit_i8_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i8_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<i32>> {
    #[inline]
    pub unsafe fn exit_i32_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<VectorWasmType>> {
    #[inline]
    pub unsafe fn exit_u8_vector_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_vector_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<VectorU16Allocator>> {
    #[inline]
    pub unsafe fn exit_u16_vector_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_vector_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<u32>> {
    #[inline]
    pub unsafe fn exit_u32_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u32_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<DefaultExportKind>> {
    #[inline]
    pub unsafe fn exit_default_export_kind(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_default_export_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<DriverActionKind>> {
    #[inline]
    pub unsafe fn exit_driver_action_kind(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_driver_action_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<EdgeKind>> {
    #[inline]
    pub unsafe fn exit_edge_kind(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_edge_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<OpKind>> {
    #[inline]
    pub unsafe fn exit_op_kind(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_op_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<SyntheticModuleKind>> {
    #[inline]
    pub unsafe fn exit_synthetic_module_kind_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_synthetic_module_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<ThenSettleKind>> {
    #[inline]
    pub unsafe fn exit_then_settle_kind(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_then_settle_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<WrapperKind>> {
    #[inline]
    pub unsafe fn exit_wrapper_kind(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wrapper_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImplSharedFlag> {
    #[inline]
    pub unsafe fn exit_shared_flag(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_shared_flag(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn exit_fuzz_ext_mul_pairwise_tree_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImplGenericKind> {
    #[inline]
    pub unsafe fn exit_generic_kind_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_generic_kind_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<Nullability>> {
    #[inline]
    pub unsafe fn exit_nullability(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_nullability_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn exit_value_type(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_type_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit_wasm_opcode_element_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_wasm_opcode_element_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<FilterImpl<VectorFuzzBinopOpAllocator>> {
    #[inline]
    pub unsafe fn exit_fuzz_binop_op_vector_filter_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_binop_op_vector_filter_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<FilterImpl<FlagsPropertyHandlerFlags>> {
    #[inline]
    pub unsafe fn exit_flags_filter_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_flags_filter_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn exit_i8_in_range_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i8_in_range_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn exit_i32_in_range_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_in_range_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn exit_u8_in_range_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_in_range_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<InRangeImpl<u32>> {
    #[inline]
    pub unsafe fn exit_u32_in_range_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u32_in_range_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<InRegexpImpl> {
    #[inline]
    pub unsafe fn exit_in_regexp_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_in_regexp_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplBool> {
    #[inline]
    pub unsafe fn exit_arbitrary_json_primitive_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_json_primitive_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplF64> {
    #[inline]
    pub unsafe fn exit_arbitrary_json_primitive_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_json_primitive_closure_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplStringBasicString> {
    #[inline]
    pub unsafe fn exit_arbitrary_json_primitive_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_json_primitive_closure_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplFlag> {
    #[inline]
    pub unsafe fn exit_arbitrary_flags_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_flags_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl<T: Copy> TraversalContext<MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(t.p(), get_type_name(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }
}

impl<T: Copy>
    TraversalContext<
        MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn exit_2(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_bytes_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplI32> {
    #[inline]
    pub unsafe fn exit_arbitrary_binop_structure_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_binop_structure_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplU8> {
    #[inline]
    pub unsafe fn exit_ext_mul_pairwise_tree_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_ext_mul_pairwise_tree_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplNumType> {
    #[inline]
    pub unsafe fn exit_constructor_of_closure_map_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_constructor_of_closure_map_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplArbitraryBinopStructureClosure> {
    #[inline]
    pub unsafe fn exit_constructor_of_closure_map_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_constructor_of_closure_map_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplNullability> {
    #[inline]
    pub unsafe fn exit_constructor_of_closure_map_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_constructor_of_closure_map_impl_3(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplU32> {
    #[inline]
    pub unsafe fn exit_constructor_of_closure_map_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_constructor_of_closure_map_impl_4(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplNumTypeVariant> {
    #[inline]
    pub unsafe fn exit_constructor_of_closure_map_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_constructor_of_closure_map_impl_5(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplStringMap> {
    #[inline]
    pub unsafe fn exit_fn(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(t.p(), get_type_name_fn(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplValueVector> {
    #[inline]
    pub unsafe fn exit_fn(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(t.p(), get_type_name_fn_2(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<MapImplValue> {
    #[inline]
    pub unsafe fn exit_fn(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(t.p(), get_type_name_fn_3(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplValue> {
    #[inline]
    pub unsafe fn exit_value_domain_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_domain_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplFn> {
    #[inline]
    pub unsafe fn exit_value_domain_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_value_domain_one_of_impl_2(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn exit_recursion_group_aggregate_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_recursion_group_aggregate_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplFlag> {
    #[inline]
    pub unsafe fn exit_flag_bit_flag_combination_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_flag_bit_flag_combination_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplI32> {
    #[inline]
    pub unsafe fn exit_i32_element_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i32_element_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplU8> {
    #[inline]
    pub unsafe fn exit_u8_vector_element_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u8_vector_element_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplU16> {
    #[inline]
    pub unsafe fn exit_u16_vector_element_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u16_vector_element_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplU32> {
    #[inline]
    pub unsafe fn exit_u32_element_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_u32_element_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplFuzzExtMulPairwiseTree> {
    #[inline]
    pub unsafe fn exit_fuzz_ext_mul_pairwise_tree_element_of_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplI8> {
    #[inline]
    pub unsafe fn exit_i8_in_range_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_i8_in_range_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<OneOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn exit_constructor_of_closure_map_impl_one_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_constructor_of_closure_map_impl_one_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ReversibleMapImplArbitraryFloat32Closure> {
    #[inline]
    pub unsafe fn exit_arbitrary_float32_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_float32_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<ReversibleMapImplArbitrarySimdClosure> {
    #[inline]
    pub unsafe fn exit_arbitrary_simd_closure(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_arbitrary_simd_closure(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<UntypedDomainConcept> {
    #[inline]
    pub unsafe fn exit_untyped_domain_concept(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_untyped_domain_concept(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn exit_generic_kind_variant_variant_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_generic_kind_variant_variant_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<VariantOfImplFunctionType> {
    #[inline]
    pub unsafe fn exit_function_type_variant_variant_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_function_type_variant_variant_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn exit_num_type_variant_variant_of_impl(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_num_type_variant_variant_of_impl(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

impl TraversalContext<InGrammarImpl> {
    #[inline]
    pub unsafe fn exit_pattern_node(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*(*this).state).error_trace, {
                    <basic_string<i8>>::construct_with_t(
                        t.p(),
                        get_type_name_pattern_node(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
        }
    }
}

pub type TraversalContextPassthroughTagString = TraversalContextPassthroughTag<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
>;

pub type TraversalContextPassthroughTagBool = TraversalContextPassthroughTag<ElementOfImpl<bool, VectorBoolAllocator>>;

pub trait FailWithBudgetExceeded_4: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

pub trait FailWithBudgetExceeded: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

pub trait FailWithBudgetExceeded_3: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

pub trait FailWithBudgetExceeded_2: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

impl FailWithBudgetExceeded_4 for TraversalContext<SequenceContainerOfImplI8ArbitraryImpl> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplI8ArbitraryImpl>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_4 for TraversalContext<SequenceContainerOfImplI8InRangeImpl> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplI8InRangeImpl>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplValue> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplValue>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_3 for TraversalContext<SequenceContainerOfImplI32> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplI32>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_3 for TraversalContext<SequenceContainerOfImplU8> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplU8>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_2 for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_2
    for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl>
{
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_3 for TraversalContext<SequenceContainerOfImplU16> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplU16>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_2 for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl>::fail_with_budget_exceeded(
            this,
        )
    }
}

impl FailWithBudgetExceeded_2
    for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl>
{
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplDriverActionSpec> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplDriverActionSpec>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplEdgeSpec> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplEdgeSpec>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplSourceModuleSpec> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplSourceModuleSpec>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplStmtSpec> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplStmtSpec>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_2 for TraversalContext<SequenceContainerOfImplSyntheticModuleKind> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplSyntheticModuleKind>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplFuzzBinopOp> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplFuzzBinopOp>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplFieldType> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplFieldType>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded for TraversalContext<SequenceContainerOfImplModule> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplModule>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_2 for TraversalContext<SequenceContainerOfImplRecursionGroup> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplRecursionGroup>::fail_with_budget_exceeded(this)
    }
}

impl FailWithBudgetExceeded_2 for TraversalContext<SequenceContainerOfImplConstructorOfClosureValType> {
    #[inline(always)]
    unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplConstructorOfClosureValType>::fail_with_budget_exceeded(this)
    }
}

pub trait Exit: Sized {
    unsafe fn exit(this: *mut Self);
}

impl Exit for TraversalContext<Domain<Value>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<Value>>::exit_value_domain(this) }
}

impl Exit for TraversalContext<Domain<VectorWasmType>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<VectorWasmType>>::exit_u8_vector_domain(this) }
}

impl Exit for TraversalContext<Domain<VectorU16Allocator>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<VectorU16Allocator>>::exit_u16_vector_domain(this) }
}

impl Exit for TraversalContext<Domain<VectorFuzzBinopOpAllocator>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<Domain<VectorFuzzBinopOpAllocator>>::exit_fuzz_binop_op_vector_domain(this)
    }
}

impl Exit for TraversalContext<Domain<FlagsPropertyHandlerFlags>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<FlagsPropertyHandlerFlags>>::exit_flags_domain(this) }
}

impl Exit for TraversalContext<Domain<Float32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<Float32>>::exit_float32(this) }
}

impl Exit for TraversalContext<Domain<Simd128>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<Simd128>>::exit_simd128_domain(this) }
}

impl Exit for TraversalContext<Domain<FuzzBinopOp>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<FuzzBinopOp>>::exit_fuzz_binop_op_domain(this) }
}

impl Exit for TraversalContext<Domain<FuzzExtMulPairwiseTree>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<Domain<FuzzExtMulPairwiseTree>>::exit_fuzz_ext_mul_pairwise_tree_domain(this)
    }
}

impl Exit for TraversalContext<Domain<Module>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<Domain<Module>>::exit_module_domain(this) }
}

impl Exit for TraversalContext<IndirectDomain> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<IndirectDomain>::exit_value_indirect_domain(this) }
}

impl Exit for TraversalContext<OwningDomain> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<OwningDomain>::exit_value_owning_domain(this) }
}

impl Exit for TraversalContext<AggregateOfImplI32ArbitraryImplI32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplI32ArbitraryImplI32>::exit_i32_array_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplU8InRangeImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplU8InRangeImpl>::exit_u8_array_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplSimd128DomainSimd128> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplSimd128DomainSimd128>::exit_simd128_array_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplSimd128Domain> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplSimd128Domain>::exit_simd128_array_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplSimd128DomainSimd128Domain>::exit_simd128_array_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplStringArbitraryImplStringPair> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplStringArbitraryImplStringPair>::exit_string_pair_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplI32ArbitraryImplBool> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplI32ArbitraryImplBool>::exit_i32_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplI32ArbitraryImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplI32ArbitraryImpl>::exit_i32_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplI32InRangeImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplI32InRangeImpl>::exit_i32_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplSimd128ArrayAggregateOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplSimd128ArrayAggregateOfImpl>::exit_simd128_array_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplI32SetAssociativeContainerOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplI32SetAssociativeContainerOfImpl>::exit_i32_set_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplStringSequenceContainerOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplStringSequenceContainerOfImpl>::exit_string_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplPatternNodeU8> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplPatternNodeU8>::exit_string_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplPatternNodeU16> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplPatternNodeU16>::exit_string_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplStringArbitraryImplStringTuple> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplStringArbitraryImplStringTuple>::exit_string_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplFn> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<AggregateOfImplFn>::exit_string_tuple_aggregate_of_impl(this) }
}

impl Exit for TraversalContext<AggregateOfImplI32VectorSequenceContainerOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplI32VectorSequenceContainerOfImpl>::exit_i32_vector_tuple_aggregate_of_impl(
            this,
        )
    }
}

impl Exit for TraversalContext<AggregateOfImplModule> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplModule>::exit_module_vector_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplModuleGraphSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplModuleGraphSpec>::exit_module_graph_spec_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWasmOpcodeBool> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWasmOpcodeBool>::exit_wasm_opcode_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWasmOpcode> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWasmOpcode>::exit_wasm_opcode_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWasmOpcodeWasmOpcode> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWasmOpcodeWasmOpcode>::exit_wasm_opcode_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWasmOpcodeFuzzBinopOp> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWasmOpcodeFuzzBinopOp>::exit_wasm_opcode_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWasmOpcodeSimd128> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWasmOpcodeSimd128>::exit_wasm_opcode_tuple_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl>::exit_wasm_opcode_tuple_aggregate_of_impl(
            this,
        )
    }
}

impl Exit for TraversalContext<AggregateOfImplDriverActionKind> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplDriverActionKind>::exit_driver_action_spec_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplU8ArbitraryImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplU8ArbitraryImpl>::exit_edge_spec_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplSourceModuleSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplSourceModuleSpec>::exit_module_graph_spec_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplEdgeSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplEdgeSpec>::exit_source_module_spec_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplWrapperKind> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplWrapperKind>::exit_stmt_spec_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplThenSettleKind> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<AggregateOfImplThenSettleKind>::exit_then_export_spec(this) }
}

impl Exit for TraversalContext<AggregateOfImplFieldTypeAggregateOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplFieldTypeAggregateOfImpl>::exit_array_type(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplConstructorOfClosure> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplConstructorOfClosure>::exit_field_type_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplValType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplValType>::exit_function_type_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplRecursionGroup> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplRecursionGroup>::exit_module_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplValueType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplValueType>::exit_num_type_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplSubType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplSubType>::exit_recursion_group_aggregate_of_impl(this)
    }
}

impl Exit for TraversalContext<AggregateOfImplFieldTypeVectorSequenceContainerOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AggregateOfImplFieldTypeVectorSequenceContainerOfImpl>::exit_struct_type(this)
    }
}

impl Exit for TraversalContext<ArbitraryImplBool> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImplBool>::exit_bool_arbitrary_impl(this) }
}

impl Exit for TraversalContext<ArbitraryImpl<i8>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImpl<i8>>::exit_i8_arbitrary_impl(this) }
}

impl Exit for TraversalContext<ArbitraryImplF64> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImplF64>::exit_f64(this) }
}

impl Exit for TraversalContext<ArbitraryImpl<i32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImpl<i32>>::exit_i32_arbitrary_impl(this) }
}

impl Exit for TraversalContext<ArbitraryImpl<u8>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImpl<u8>>::exit_u8_arbitrary_impl(this) }
}

impl Exit for TraversalContext<ArbitraryImpl<u32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImpl<u32>>::exit_u32_arbitrary_impl(this) }
}

impl Exit for TraversalContext<ArbitraryImpl<u16>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ArbitraryImpl<u16>>::exit_u16_arbitrary_impl(this) }
}

impl Exit for TraversalContextString {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContextString::exit_string_map_associative_container_of_impl(this) }
}

impl Exit for TraversalContext<AssociativeContainerOfImplI32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<AssociativeContainerOfImplI32>::exit_i32_set_associative_container_of_impl(this)
    }
}

impl Exit for TraversalContext<BitFlagCombinationOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<BitFlagCombinationOfImpl>::exit_flag_bit_flag_combination_of_impl(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<Value>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<Value>>::exit_value_element_of_impl(this) }
}

impl Exit for TraversalContextBool {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContextBool::exit_bool_element_of_impl(this) }
}

impl Exit for TraversalContext<ElementOfImpl<i8>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<i8>>::exit_i8_element_of_impl(this) }
}

impl Exit for TraversalContext<ElementOfImpl<i32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<i32>>::exit_i32_element_of_impl(this) }
}

impl Exit for TraversalContext<ElementOfImpl<VectorWasmType>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImpl<VectorWasmType>>::exit_u8_vector_element_of_impl(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<VectorU16Allocator>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImpl<VectorU16Allocator>>::exit_u16_vector_element_of_impl(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<u32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<u32>>::exit_u32_element_of_impl(this) }
}

impl Exit for TraversalContext<ElementOfImpl<DefaultExportKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImpl<DefaultExportKind>>::exit_default_export_kind(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<DriverActionKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImpl<DriverActionKind>>::exit_driver_action_kind(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<EdgeKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<EdgeKind>>::exit_edge_kind(this) }
}

impl Exit for TraversalContext<ElementOfImpl<OpKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<OpKind>>::exit_op_kind(this) }
}

impl Exit for TraversalContext<ElementOfImpl<SyntheticModuleKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImpl<SyntheticModuleKind>>::exit_synthetic_module_kind_element_of_impl(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<ThenSettleKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<ThenSettleKind>>::exit_then_settle_kind(this) }
}

impl Exit for TraversalContext<ElementOfImpl<WrapperKind>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<WrapperKind>>::exit_wrapper_kind(this) }
}

impl Exit for TraversalContext<ElementOfImplSharedFlag> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImplSharedFlag>::exit_shared_flag(this) }
}

impl Exit for TraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImpl<FuzzExtMulPairwiseTree>>::exit_fuzz_ext_mul_pairwise_tree_element_of_impl(this)
    }
}

impl Exit for TraversalContext<ElementOfImplGenericKind> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImplGenericKind>::exit_generic_kind_element_of_impl(this)
    }
}

impl Exit for TraversalContext<ElementOfImpl<Nullability>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<Nullability>>::exit_nullability(this) }
}

impl Exit for TraversalContext<ElementOfImpl<ValueType>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<ElementOfImpl<ValueType>>::exit_value_type(this) }
}

impl Exit for TraversalContext<ElementOfImplWasmOpcode> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ElementOfImplWasmOpcode>::exit_wasm_opcode_element_of_impl(this)
    }
}

impl Exit for TraversalContext<FilterImpl<VectorFuzzBinopOpAllocator>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<FilterImpl<VectorFuzzBinopOpAllocator>>::exit_fuzz_binop_op_vector_filter_impl(this)
    }
}

impl Exit for TraversalContext<FilterImpl<FlagsPropertyHandlerFlags>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<FilterImpl<FlagsPropertyHandlerFlags>>::exit_flags_filter_impl(this)
    }
}

impl Exit for TraversalContext<InRangeImpl<i8>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<InRangeImpl<i8>>::exit_i8_in_range_impl(this) }
}

impl Exit for TraversalContext<InRangeImpl<i32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<InRangeImpl<i32>>::exit_i32_in_range_impl(this) }
}

impl Exit for TraversalContext<InRangeImpl<u8>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<InRangeImpl<u8>>::exit_u8_in_range_impl(this) }
}

impl Exit for TraversalContext<InRangeImpl<u32>> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<InRangeImpl<u32>>::exit_u32_in_range_impl(this) }
}

impl Exit for TraversalContext<InRegexpImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<InRegexpImpl>::exit_in_regexp_impl(this) }
}

impl Exit for TraversalContext<MapImplBool> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplBool>::exit_arbitrary_json_primitive_closure(this) }
}

impl Exit for TraversalContext<MapImplF64> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplF64>::exit_arbitrary_json_primitive_closure(this) }
}

impl Exit for TraversalContext<MapImplStringBasicString> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<MapImplStringBasicString>::exit_arbitrary_json_primitive_closure(this)
    }
}

impl Exit for TraversalContext<MapImplFlag> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplFlag>::exit_arbitrary_flags_closure(this) }
}

impl<T: Copy> Exit
    for TraversalContext<MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>>::exit(
            this,
        )
    }
}

impl<T: Copy> Exit
    for TraversalContext<
        MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
        >::exit_2(this)
    }
}

impl Exit for TraversalContext<MapImplI32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplI32>::exit_arbitrary_binop_structure_closure(this) }
}

impl Exit for TraversalContext<MapImplU8> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplU8>::exit_ext_mul_pairwise_tree_closure(this) }
}

impl Exit for TraversalContext<MapImplNumType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplNumType>::exit_constructor_of_closure_map_impl(this) }
}

impl Exit for TraversalContext<MapImplArbitraryBinopStructureClosure> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<MapImplArbitraryBinopStructureClosure>::exit_constructor_of_closure_map_impl(this)
    }
}

impl Exit for TraversalContext<MapImplNullability> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<MapImplNullability>::exit_constructor_of_closure_map_impl(this)
    }
}

impl Exit for TraversalContext<MapImplU32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplU32>::exit_constructor_of_closure_map_impl(this) }
}

impl Exit for TraversalContext<MapImplNumTypeVariant> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<MapImplNumTypeVariant>::exit_constructor_of_closure_map_impl(this)
    }
}

impl Exit for TraversalContext<MapImplStringMap> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplStringMap>::exit_fn(this) }
}

impl Exit for TraversalContext<MapImplValueVector> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplValueVector>::exit_fn(this) }
}

impl Exit for TraversalContext<MapImplValue> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<MapImplValue>::exit_fn(this) }
}

impl Exit for TraversalContext<OneOfImplValue> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<OneOfImplValue>::exit_value_domain_one_of_impl(this) }
}

impl Exit for TraversalContext<OneOfImplFn> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<OneOfImplFn>::exit_value_domain_one_of_impl(this) }
}

impl Exit for TraversalContext<OneOfImplRecursionGroup> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<OneOfImplRecursionGroup>::exit_recursion_group_aggregate_of_impl_one_of_impl(this)
    }
}

impl Exit for TraversalContext<OneOfImplFlag> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<OneOfImplFlag>::exit_flag_bit_flag_combination_of_impl_one_of_impl(this)
    }
}

impl Exit for TraversalContext<OneOfImplI32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<OneOfImplI32>::exit_i32_element_of_impl_one_of_impl(this) }
}

impl Exit for TraversalContext<OneOfImplU8> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<OneOfImplU8>::exit_u8_vector_element_of_impl_one_of_impl(this)
    }
}

impl Exit for TraversalContext<OneOfImplU16> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<OneOfImplU16>::exit_u16_vector_element_of_impl_one_of_impl(this)
    }
}

impl Exit for TraversalContext<OneOfImplU32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<OneOfImplU32>::exit_u32_element_of_impl_one_of_impl(this) }
}

impl Exit for TraversalContext<OneOfImplFuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<OneOfImplFuzzExtMulPairwiseTree>::exit_fuzz_ext_mul_pairwise_tree_element_of_impl_one_of_impl(
            this,
        )
    }
}

impl Exit for TraversalContext<OneOfImplI8> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<OneOfImplI8>::exit_i8_in_range_impl_one_of_impl(this) }
}

impl Exit for TraversalContext<OneOfImplConstructorOfClosure> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<OneOfImplConstructorOfClosure>::exit_constructor_of_closure_map_impl_one_of_impl(this)
    }
}

impl Exit for TraversalContext<ReversibleMapImplArbitraryFloat32Closure> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ReversibleMapImplArbitraryFloat32Closure>::exit_arbitrary_float32_closure(this)
    }
}

impl Exit for TraversalContext<ReversibleMapImplArbitrarySimdClosure> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<ReversibleMapImplArbitrarySimdClosure>::exit_arbitrary_simd_closure(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplI8ArbitraryImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplI8ArbitraryImpl>::exit_string_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplI8InRangeImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplI8InRangeImpl>::exit_string_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplValue> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplValue>::exit_value_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplI32> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplI32>::exit_i32_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplU8> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplU8>::exit_u8_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl>::exit_u8_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl>::exit_u8_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplU16> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplU16>::exit_u16_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl>::exit_u16_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl>::exit_u16_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplDriverActionSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplDriverActionSpec>::exit_driver_action_spec_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplEdgeSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplEdgeSpec>::exit_edge_spec_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplSourceModuleSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplSourceModuleSpec>::exit_source_module_spec_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplStmtSpec> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplStmtSpec>::exit_stmt_spec_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplSyntheticModuleKind> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplSyntheticModuleKind>::exit_synthetic_module_kind_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplFuzzBinopOp> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplFuzzBinopOp>::exit_fuzz_binop_op_vector_sequence_container_of_impl(
            this,
        )
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplFieldType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplFieldType>::exit_field_type_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplModule> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplModule>::exit_module_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplRecursionGroup> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplRecursionGroup>::exit_recursion_group_vector_sequence_container_of_impl(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplConstructorOfClosureSubType>::exit_sub_type(this)
    }
}

impl Exit for TraversalContext<SequenceContainerOfImplConstructorOfClosureValType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<SequenceContainerOfImplConstructorOfClosureValType>::exit_val_type(this)
    }
}

impl Exit for TraversalContext<UntypedDomainConcept> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<UntypedDomainConcept>::exit_untyped_domain_concept(this) }
}

impl Exit for TraversalContext<VariantOfImplGenericKind> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<VariantOfImplGenericKind>::exit_generic_kind_variant_variant_of_impl(this)
    }
}

impl Exit for TraversalContext<VariantOfImplFunctionType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<VariantOfImplFunctionType>::exit_function_type_variant_variant_of_impl(this)
    }
}

impl Exit for TraversalContext<VariantOfImplNumType> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<VariantOfImplNumType>::exit_num_type_variant_variant_of_impl(this)
    }
}

impl Exit for TraversalContext<InGrammarImpl> {
    #[inline(always)]
    unsafe fn exit(this: *mut Self) { TraversalContext::<InGrammarImpl>::exit_pattern_node(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext<DomainType> {
    pub base: TraversalContext<DomainType>,
    pub _of: std::marker::PhantomData<DomainType>,
}

impl<DomainType: Copy> InitTraversalContext<DomainType> {
    #[inline]
    pub unsafe fn new_traversal_state(p1: *mut TraversalState, p2: TraversalContextPassthroughTag<DomainType>) -> Self {
        Self { base: TraversalContext::<DomainType>::with_state(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        TraversalContext<DomainType>: Exit,
    {
        TraversalContext::<DomainType>::destroy(this as *mut TraversalContext<DomainType>);
    }

    #[inline]
    pub unsafe fn passthrough<OtherDomain: Copy>(ret: *mut Self, other: *const InitTraversalContext<OtherDomain>) {
        *ret = Self::new_traversal_state(
            TraversalContext::<OtherDomain>::state(other as *const TraversalContext<OtherDomain>),
            TraversalContextPassthroughTag::<DomainType> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            base: TraversalContext::<DomainType>::new::<OtherDomain>(other as *const TraversalContext<OtherDomain>),
            _of: std::marker::PhantomData,
        };
        Self::decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self) {
        if (*(*this).base.state).init_budget >= 0 {
            (*(*this).base.state).init_budget = (*(*this).base.state).init_budget.wrapping_sub(1);
        }
    }
}

pub type InitTraversalContextString =
    InitTraversalContext<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>;

pub type InitTraversalContextBool = InitTraversalContext<ElementOfImpl<bool, VectorBoolAllocator>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContextGenericKind {
    pub base: TraversalContext<ElementOfImplGenericKind>,
}

impl InitTraversalContextGenericKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContextPassthroughTag<ElementOfImplGenericKind>) -> Self {
        Self { base: TraversalContext::<ElementOfImplGenericKind>::with_state(p1, p2) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TraversalContext::<ElementOfImplGenericKind>::destroy(this as *mut TraversalContext<ElementOfImplGenericKind>);
    }

    #[inline]
    pub unsafe fn passthrough(ret: *mut Self, other: *const InitTraversalContext<UntypedDomainConcept>) {
        *ret = Self::new(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContextPassthroughTag::<ElementOfImplGenericKind> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContextWasmOpcode {
    pub base: TraversalContext<ElementOfImplWasmOpcode>,
}

impl InitTraversalContextWasmOpcode {
    #[inline]
    pub unsafe fn new_traversal_state(
        p1: *mut TraversalState,
        p2: TraversalContextPassthroughTag<ElementOfImplWasmOpcode>,
    ) -> Self {
        Self { base: TraversalContext::<ElementOfImplWasmOpcode>::with_state(p1, p2) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TraversalContext::<ElementOfImplWasmOpcode>::destroy(this as *mut TraversalContext<ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn passthrough(ret: *mut Self, other: *const InitTraversalContext<UntypedDomainConcept>) {
        *ret = Self::new_traversal_state(
            TraversalContext::<UntypedDomainConcept>::state(other as *const TraversalContext<UntypedDomainConcept>),
            TraversalContextPassthroughTag::<ElementOfImplWasmOpcode> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this = Self {
            base: TraversalContext::<ElementOfImplWasmOpcode>::new::<OtherDomain>(
                other as *const TraversalContext<OtherDomain>,
            ),
        };
        Self::decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self) {
        if (*(*this).base.state).init_budget >= 0 {
            (*(*this).base.state).init_budget = (*(*this).base.state).init_budget.wrapping_sub(1);
        }
    }
}

impl<DomainType: Copy> rt::Destroy for InitTraversalContext<DomainType>
where
    TraversalContext<DomainType>: Exit,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext<DomainType>) { InitTraversalContext::<DomainType>::destroy(this) }
}

impl rt::Destroy for InitTraversalContextGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContextGenericKind) { InitTraversalContextGenericKind::destroy(this) }
}

impl rt::Destroy for InitTraversalContextWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContextWasmOpcode) { InitTraversalContextWasmOpcode::destroy(this) }
}

pub trait New<OtherDomain>: Sized {
    unsafe fn new(other: *const InitTraversalContext<OtherDomain>) -> Self;
}

impl<OtherDomain: Copy, DomainType: Copy> New<OtherDomain> for InitTraversalContext<DomainType> {
    #[inline(always)]
    unsafe fn new(other: *const InitTraversalContext<OtherDomain>) -> Self {
        InitTraversalContext::<DomainType>::new::<OtherDomain>(other)
    }
}

impl<OtherDomain: Copy> New<OtherDomain> for InitTraversalContextWasmOpcode {
    #[inline(always)]
    unsafe fn new(other: *const InitTraversalContext<OtherDomain>) -> Self {
        InitTraversalContextWasmOpcode::new::<OtherDomain>(other)
    }
}
