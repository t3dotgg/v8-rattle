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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::absl::log::internal::check_op::check_gt_impl;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::str_format_with_arg;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::json::value::Value;
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleI8Variant, TupleInRangeImpl, TupleOneOfImpl};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::tuple::TupleI8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::resource_exhausted_error;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    get_type_name_arbitrary_binop_structure_closure, get_type_name_arbitrary_flags_closure,
    get_type_name_arbitrary_float32_closure, get_type_name_arbitrary_json_primitive_closure,
    get_type_name_arbitrary_json_primitive_closure_2, get_type_name_arbitrary_json_primitive_closure_3,
    get_type_name_arbitrary_simd_closure, get_type_name_array_type_aggregate_of_impl,
    get_type_name_bool_arbitrary_impl, get_type_name_bool_element_of_impl, get_type_name_constructor_of_closure,
    get_type_name_constructor_of_closure_2, get_type_name_constructor_of_closure_3,
    get_type_name_constructor_of_closure_4, get_type_name_constructor_of_closure_5,
    get_type_name_constructor_of_closure_one_of_impl, get_type_name_default_export_kind_element_of_impl,
    get_type_name_driver_action_kind_element_of_impl, get_type_name_driver_action_spec_aggregate_of_impl,
    get_type_name_driver_action_spec_vector, get_type_name_edge_kind_element_of_impl,
    get_type_name_edge_spec_aggregate_of_impl, get_type_name_edge_spec_vector,
    get_type_name_ext_mul_pairwise_tree_closure, get_type_name_f64, get_type_name_field_type_aggregate_of_impl,
    get_type_name_field_type_vector, get_type_name_flag_bit_flag_combination_of_impl, get_type_name_flag_one_of_impl,
    get_type_name_flags_domain, get_type_name_flags_filter_impl, get_type_name_float32, get_type_name_fn,
    get_type_name_fn_2, get_type_name_fn_3, get_type_name_function_type_aggregate_of_impl,
    get_type_name_function_type_variant, get_type_name_fuzz_binop_op_domain, get_type_name_fuzz_binop_op_domain_2,
    get_type_name_fuzz_binop_op_filter_impl, get_type_name_fuzz_binop_op_sequence_container_of_impl,
    get_type_name_fuzz_ext_mul_pairwise_tree_domain, get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl,
    get_type_name_fuzz_ext_mul_pairwise_tree_one_of_impl, get_type_name_generic_kind_element_of_impl,
    get_type_name_generic_kind_variant, get_type_name_i32_aggregate_of_impl_array,
    get_type_name_i32_aggregate_of_impl_set, get_type_name_i32_aggregate_of_impl_tuple,
    get_type_name_i32_aggregate_of_impl_tuple_2, get_type_name_i32_aggregate_of_impl_tuple_3,
    get_type_name_i32_aggregate_of_impl_vector, get_type_name_i32_arbitrary_impl,
    get_type_name_i32_associative_container_of_impl, get_type_name_i32_element_of_impl,
    get_type_name_i32_in_range_impl, get_type_name_i32_one_of_impl, get_type_name_i32_sequence_container_of_impl,
    get_type_name_i8_arbitrary_impl, get_type_name_i8_element_of_impl, get_type_name_i8_in_range_impl,
    get_type_name_i8_one_of_impl, get_type_name_in_regexp_impl,
    get_type_name_module_aggregate_of_impl_aggregate_of_impl, get_type_name_module_aggregate_of_impl_vector,
    get_type_name_module_domain, get_type_name_module_graph_spec_aggregate_of_impl,
    get_type_name_module_graph_spec_tuple_aggregate_of_impl, get_type_name_module_sequence_container_of_impl,
    get_type_name_nullability_element_of_impl, get_type_name_num_type_aggregate_of_impl,
    get_type_name_num_type_variant, get_type_name_op_kind_element_of_impl, get_type_name_pattern_node,
    get_type_name_recursion_group_aggregate_of_impl, get_type_name_recursion_group_one_of_impl,
    get_type_name_recursion_group_sequence_container_of_impl, get_type_name_shared_flag,
    get_type_name_simd128_aggregate_of_impl_aggregate_of_impl,
    get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_2,
    get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_3, get_type_name_simd128_aggregate_of_impl_tuple,
    get_type_name_simd128_domain, get_type_name_source_module_spec_aggregate_of_impl,
    get_type_name_source_module_spec_vector, get_type_name_stmt_spec_aggregate_of_impl, get_type_name_stmt_spec_vector,
    get_type_name_string_aggregate_of_impl_pair, get_type_name_string_aggregate_of_impl_tuple,
    get_type_name_string_aggregate_of_impl_tuple_2, get_type_name_string_aggregate_of_impl_tuple_3,
    get_type_name_string_aggregate_of_impl_tuple_4, get_type_name_string_aggregate_of_impl_tuple_5,
    get_type_name_string_associative_container_of_impl, get_type_name_string_sequence_container_of_impl,
    get_type_name_string_sequence_container_of_impl_2, get_type_name_struct_type_aggregate_of_impl,
    get_type_name_sub_type_vector, get_type_name_synthetic_module_kind_element_of_impl,
    get_type_name_synthetic_module_kind_vector, get_type_name_then_export_spec_aggregate_of_impl,
    get_type_name_then_settle_kind_element_of_impl, get_type_name_u16_arbitrary_impl, get_type_name_u16_domain,
    get_type_name_u16_element_of_impl, get_type_name_u16_one_of_impl, get_type_name_u16_sequence_container_of_impl,
    get_type_name_u16_sequence_container_of_impl_2, get_type_name_u16_sequence_container_of_impl_3,
    get_type_name_u32_arbitrary_impl, get_type_name_u32_element_of_impl, get_type_name_u32_in_range_impl,
    get_type_name_u32_one_of_impl, get_type_name_u8_aggregate_of_impl, get_type_name_u8_arbitrary_impl,
    get_type_name_u8_domain, get_type_name_u8_element_of_impl, get_type_name_u8_in_range_impl,
    get_type_name_u8_one_of_impl, get_type_name_u8_sequence_container_of_impl,
    get_type_name_u8_sequence_container_of_impl_2, get_type_name_u8_sequence_container_of_impl_3,
    get_type_name_untyped_domain_concept, get_type_name_val_type_vector, get_type_name_value_domain,
    get_type_name_value_element_of_impl, get_type_name_value_indirect_domain, get_type_name_value_one_of_impl,
    get_type_name_value_one_of_impl_2, get_type_name_value_owning_domain,
    get_type_name_value_sequence_container_of_impl, get_type_name_value_type_element_of_impl,
    get_type_name_wasm_opcode_aggregate_of_impl, get_type_name_wasm_opcode_aggregate_of_impl_2,
    get_type_name_wasm_opcode_aggregate_of_impl_3, get_type_name_wasm_opcode_aggregate_of_impl_4,
    get_type_name_wasm_opcode_aggregate_of_impl_5, get_type_name_wasm_opcode_aggregate_of_impl_6,
    get_type_name_wasm_opcode_element_of_impl, get_type_name_wrapper_kind_element_of_impl,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{IndirectDomain, OwningDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec,
    AggregateOfImplFieldType, AggregateOfImplFloat32, AggregateOfImplFn, AggregateOfImplI32,
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128, AggregateOfImplI32InRangeImplWasmOpcode,
    AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplOpKind, AggregateOfImplRecursionGroup, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU16, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, NewWithOther,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, FailWithBudgetExceeded, FailWithBudgetExceeded_2, FailWithBudgetExceeded_3,
    FailWithBudgetExceeded_4, SequenceContainerOfImpl, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplFuzzBinopOp,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::UntypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplF64, MapImplFlag, MapImplI32, MapImplI32InRangeImpl,
    MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag, MapImplStringBasicString, MapImplStringMap, MapImplValue,
    MapImplValueVector, MapImplWasmOpcode, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplExtMulPairwiseTreeClosure, OneOfImplMapImpl, OneOfImplU16, OneOfImplU8, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{get_type_name, get_type_name_2};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalState {
    /// The maximum node depth during domain initialization and mutation.
    pub depth_budget: i32,
    /// The maximum number of added nodes during domain initialization.
    pub init_budget: i32,
    pub status: Status,
    pub error_trace: vector<string, allocator<string>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext<DomainType> {
    pub state: *mut TraversalState,
    pub enter_ok: bool,
    pub entered: bool,
    pub _of: PhantomData<DomainType>,
}

pub type TraversalContextU8Domain = TraversalContext<Domain<vector<u8, allocator<u8>>>>;

pub type TraversalContextU16Domain = TraversalContext<Domain<vector<u16, allocator<u16>>>>;

pub type TraversalContextFuzzBinopOpDomain = TraversalContext<Domain<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>;

pub type TraversalContextI32 = TraversalContext<AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>>;

pub type TraversalContextU8ElementOfImpl = TraversalContext<ElementOfImpl<vector<u8, allocator<u8>>>>;

pub type TraversalContextU16ElementOfImpl = TraversalContext<ElementOfImpl<vector<u16, allocator<u16>>>>;

pub type TraversalContextFuzzBinopOpFilterImpl =
    TraversalContext<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>;

pub type TraversalContextValue =
    TraversalContext<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PassthroughTag<DomainType> {
    pub _empty: u8,
    pub _of: PhantomData<DomainType>,
}

impl<DomainType: Copy> TraversalContext<DomainType> {
    #[inline]
    pub unsafe fn with_state(state: *mut TraversalState, p2: PassthroughTag<DomainType>) -> Self {
        Self { state, enter_ok: false, entered: false, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const TraversalContext<OtherDomain>) -> Self {
        let mut this =
            Self { state: TraversalContext::state(other), enter_ok: false, entered: false, _of: PhantomData };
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
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplI8InRangeImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_sequence_container_of_impl_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplValue> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_value_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplI32> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_i32_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplU8> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u8_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u8_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u8_sequence_container_of_impl_2();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u8_sequence_container_of_impl_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u8_sequence_container_of_impl_3();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u8_sequence_container_of_impl_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplU16> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u16_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u16_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u16_sequence_container_of_impl_2();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u16_sequence_container_of_impl_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_u16_sequence_container_of_impl_3();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u16_sequence_container_of_impl_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_driver_action_spec_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_driver_action_spec_vector(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplEdgeSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_edge_spec_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_edge_spec_vector(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_source_module_spec_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_source_module_spec_vector(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplStmtSpec> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_stmt_spec_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_stmt_spec_vector(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplSyntheticModuleKind> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_synthetic_module_kind_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_synthetic_module_kind_vector(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplFuzzBinopOp> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_fuzz_binop_op_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_binop_op_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_field_type_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_field_type_vector(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplModule> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_module_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_module_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_recursion_group_sequence_container_of_impl();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_recursion_group_sequence_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_sub_type_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_sub_type_vector(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<SequenceContainerOfImplConstructorOfClosureValType> {
    #[inline]
    pub unsafe fn fail_with_budget_exceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state).status) {
            {
                let mut t = rt::room!(FormatSpecTemplate<524292>);
                let mut t_3 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_4, Status);
                Status::assign_move(&raw mut (*(*this).state).status, {
                    resource_exhausted_error(
                        t_4.p(),
                        {
                            str_format_with_arg::<_, 524292, *const string_view>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<524292>::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = get_type_name_val_type_vector();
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
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_val_type_vector(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<Domain<Value>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_value_domain(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContextU8Domain {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_u8_domain(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContextU16Domain {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_u16_domain(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContextFuzzBinopOpDomain {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_binop_op_domain_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<Domain<Flags<i32, i32, i32>>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_flags_domain(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<Domain<Float32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_float32(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<Domain<Simd128>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_simd128_domain(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<Domain<FuzzBinopOp>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_binop_op_domain(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<Domain<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_ext_mul_pairwise_tree_domain(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<Domain<Module>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_module_domain(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<IndirectDomain> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_indirect_domain(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<OwningDomain> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_owning_domain(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplI32ArbitraryImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_aggregate_of_impl_array(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8InRangeImplU8> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u8_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_simd128_aggregate_of_impl_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplStringValue> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_aggregate_of_impl_pair(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8SequenceContainerOfImplBool> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_aggregate_of_impl_tuple(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8SequenceContainerOfImplI32> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_aggregate_of_impl_tuple_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplI32> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_aggregate_of_impl_tuple_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplI32InRangeImplSimd128> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_simd128_aggregate_of_impl_tuple(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplI32Set> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_aggregate_of_impl_set(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplStringStringSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_aggregate_of_impl_tuple(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8Domain> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_aggregate_of_impl_tuple_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU16> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_aggregate_of_impl_tuple_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplStringStringBasicString> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_aggregate_of_impl_tuple_4(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplFn> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_aggregate_of_impl_tuple_5(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplI32Vector> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_aggregate_of_impl_vector(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplModule> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_module_aggregate_of_impl_vector(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplModuleGraphSpec> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_module_graph_spec_tuple_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplI32InRangeImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplFloat32> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_aggregate_of_impl_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_aggregate_of_impl_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplSimd128DomainFuzzBinopOp> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_aggregate_of_impl_4(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_aggregate_of_impl_5(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_aggregate_of_impl_6(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplDriverActionKind> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_driver_action_spec_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_edge_spec_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_module_graph_spec_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8InRangeImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_source_module_spec_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplOpKind> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_stmt_spec_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_then_export_spec_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplYes> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_array_type_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_field_type_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplValType> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_function_type_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_module_aggregate_of_impl_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_num_type_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_recursion_group_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AggregateOfImplFieldType> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_struct_type_aggregate_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImplBool> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_bool_arbitrary_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImpl<i8>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i8_arbitrary_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImplF64> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_f64(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_arbitrary_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImpl<u8>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u8_arbitrary_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImpl<u32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u32_arbitrary_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ArbitraryImpl<u16>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u16_arbitrary_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_string_associative_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContextI32 {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_associative_container_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<BitFlagCombinationOfImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_flag_bit_flag_combination_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<Value>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<bool, VectorBool>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_bool_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<i8>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i8_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<i32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContextU8ElementOfImpl {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u8_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContextU16ElementOfImpl {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u16_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<u32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u32_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<DefaultExportKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_default_export_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<DriverActionKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_driver_action_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<EdgeKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_edge_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<OpKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_op_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<SyntheticModuleKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_synthetic_module_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<ThenSettleKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_then_settle_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<WrapperKind>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wrapper_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<SharedFlag>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_shared_flag(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImplGenericKind> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_generic_kind_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<Nullability>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_nullability_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_type_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_wasm_opcode_element_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContextFuzzBinopOpFilterImpl {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_binop_op_filter_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<FilterImpl<Flags<i32, i32, i32>>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_flags_filter_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_i8_in_range_impl(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_i32_in_range_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_u8_in_range_impl(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<InRangeImpl<u32>> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_u32_in_range_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<InRegexpImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_in_regexp_impl(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<MapImplBool> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_json_primitive_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplF64> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_json_primitive_closure_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplStringBasicString> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_json_primitive_closure_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplFlag> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_flags_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl<T: Copy>
    TraversalContext<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl<T: Copy>
    TraversalContext<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_2(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<MapImplI32> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_binop_structure_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplWasmOpcode> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_ext_mul_pairwise_tree_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplNumType> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_constructor_of_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplI32InRangeImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_constructor_of_closure_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplSharedFlag> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_constructor_of_closure_3(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplBoolArbitraryImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_constructor_of_closure_4(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplNumTypeVariant> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_constructor_of_closure_5(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<MapImplStringMap> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_fn(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<MapImplValueVector> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_fn_2(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<MapImplValue> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_fn_3(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<OneOfImplValue> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_one_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContextValue {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_value_one_of_impl_2(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_recursion_group_one_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplFlag> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_flag_one_of_impl(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplI32> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_i32_one_of_impl(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplU8> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_u8_one_of_impl(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<OneOfImplU16> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_u16_one_of_impl(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplU32> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_u32_one_of_impl(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplExtMulPairwiseTreeClosure> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_fuzz_ext_mul_pairwise_tree_one_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<OneOfImplI8> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_i8_one_of_impl(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

impl TraversalContext<OneOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_constructor_of_closure_one_of_impl(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ReversibleMapImplArbitraryFloat32Closure> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_float32_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<ReversibleMapImplArbitrarySimdClosure> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_arbitrary_simd_closure(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<UntypedDomainConcept> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_untyped_domain_concept(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_generic_kind_variant(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<VariantOfImplFunctionType> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(
                    get_type_name_function_type_variant(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
    }
}

impl TraversalContext<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_num_type_variant(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
        }
    }
}

impl TraversalContext<InGrammarImpl> {
    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        if (*this).entered {
            (*(*this).state).depth_budget = (*(*this).state).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok && !Status::ok(&raw const (*(*this).state).status) {
            vector::<string, allocator<string>>::push_back_string_basic_string(
                &raw mut (*(*this).state).error_trace,
                &mut rt::scoped(string::with_string_view(get_type_name_pattern_node(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

pub type PassthroughTagI32 = PassthroughTag<AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>>;

pub type PassthroughTagU8 = PassthroughTag<ElementOfImpl<vector<u8, allocator<u8>>>>;

pub type PassthroughTagU16 = PassthroughTag<ElementOfImpl<vector<u16, allocator<u16>>>>;

pub type PassthroughTagFuzzBinopOp = PassthroughTag<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>;

pub type PassthroughTagValue = PassthroughTag<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

pub trait Exit: Sized {
    unsafe fn exit(this: *mut Self);
}

rt::forward!(TraversalContext<SequenceContainerOfImplI8ArbitraryImpl> as FailWithBudgetExceeded_3: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplI8InRangeImpl> as FailWithBudgetExceeded_3: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplValue> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplI32> as FailWithBudgetExceeded_4: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplU8> as FailWithBudgetExceeded_4: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplU16> as FailWithBudgetExceeded_4: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplDriverActionSpec> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplEdgeSpec> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplSourceModuleSpec> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplStmtSpec> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplSyntheticModuleKind> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplFuzzBinopOp> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplFieldType> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplModule> as FailWithBudgetExceeded_2: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplRecursionGroup> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<SequenceContainerOfImplConstructorOfClosureValType> as FailWithBudgetExceeded: fail_with_budget_exceeded(this: *mut Self) = Self::fail_with_budget_exceeded);
rt::forward!(TraversalContext<Domain<Value>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextU8Domain as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextU16Domain as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextFuzzBinopOpDomain as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<Domain<Flags<i32, i32, i32>>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<Domain<Float32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<Domain<Simd128>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<Domain<FuzzBinopOp>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<Domain<FuzzExtMulPairwiseTree>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<Domain<Module>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<IndirectDomain> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OwningDomain> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplI32ArbitraryImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8InRangeImplU8> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplSimd128> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplSimd128DomainSimd128> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplSimd128DomainSimd128Domain> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplStringValue> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8SequenceContainerOfImplBool> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8SequenceContainerOfImplI32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplI32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplI32InRangeImplSimd128> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplI32Set> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplStringStringSequenceContainerOfImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8Domain> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU16> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplStringStringBasicString> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplFn> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplI32Vector> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplModule> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplModuleGraphSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplI32InRangeImplWasmOpcode> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplFloat32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplWasmOpcode> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplSimd128DomainFuzzBinopOp> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplWasmOpcodeElementOfImplSimd128> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplDriverActionKind> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplDriverActionSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8InRangeImplSourceModuleSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplOpKind> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplU8ArbitraryImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplYes> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplConstructorOfClosure> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplValType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplRecursionGroup> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImpl_2> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplSubType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AggregateOfImplFieldType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImplBool> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImpl<i8>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImplF64> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImpl<i32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImpl<u8>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImpl<u32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ArbitraryImpl<u16>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextI32 as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<BitFlagCombinationOfImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<Value>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<bool, VectorBool>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<i8>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<i32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextU8ElementOfImpl as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextU16ElementOfImpl as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<u32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<DefaultExportKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<DriverActionKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<EdgeKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<OpKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<SyntheticModuleKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<ThenSettleKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<WrapperKind>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<SharedFlag>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<FuzzExtMulPairwiseTree>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImplGenericKind> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<Nullability>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImpl<ValueType>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ElementOfImplWasmOpcode> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextFuzzBinopOpFilterImpl as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<FilterImpl<Flags<i32, i32, i32>>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<InRangeImpl<i8>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<InRangeImpl<i32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<InRangeImpl<u8>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<InRangeImpl<u32>> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<InRegexpImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplBool> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplF64> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplStringBasicString> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplFlag> as Exit: exit(this: *mut Self) = Self::exit);

impl<T: Copy> Exit
    for TraversalContext<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >::exit(this)
    }
}

impl<T: Copy> Exit
    for TraversalContext<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn exit(this: *mut Self) {
        TraversalContext::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
        >::exit(this)
    }
}

rt::forward!(TraversalContext<MapImplI32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplWasmOpcode> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplNumType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplI32InRangeImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplSharedFlag> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplBoolArbitraryImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplNumTypeVariant> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplStringMap> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplValueVector> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<MapImplValue> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplValue> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContextValue as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplRecursionGroup> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplFlag> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplI32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplU8> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplU16> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplU32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplExtMulPairwiseTreeClosure> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplI8> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<OneOfImplConstructorOfClosure> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ReversibleMapImplArbitraryFloat32Closure> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<ReversibleMapImplArbitrarySimdClosure> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplI8ArbitraryImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplI8InRangeImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplValue> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplI32> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplU8> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplU16> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplDriverActionSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplEdgeSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplSourceModuleSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplStmtSpec> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplSyntheticModuleKind> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplFuzzBinopOp> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplFieldType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplModule> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplRecursionGroup> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<SequenceContainerOfImplConstructorOfClosureValType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<UntypedDomainConcept> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<VariantOfImplGenericKind> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<VariantOfImplFunctionType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<VariantOfImplNumType> as Exit: exit(this: *mut Self) = Self::exit);
rt::forward!(TraversalContext<InGrammarImpl> as Exit: exit(this: *mut Self) = Self::exit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext<DomainType> {
    pub base: TraversalContext<DomainType>,
    pub _of: PhantomData<DomainType>,
}

impl<DomainType: Copy> InitTraversalContext<DomainType> {
    #[inline]
    pub unsafe fn new_traversal_state(p1: *mut TraversalState, p2: PassthroughTag<DomainType>) -> Self {
        Self { base: TraversalContext::with_state(p1, p2), _of: PhantomData }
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
            TraversalContext::state(other as *const TraversalContext<OtherDomain>),
            PassthroughTag::<DomainType> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this =
            Self { base: TraversalContext::new(other as *const TraversalContext<OtherDomain>), _of: PhantomData };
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

pub type InitTraversalContextU8Domain = InitTraversalContext<Domain<vector<u8, allocator<u8>>>>;

pub type InitTraversalContextU16Domain = InitTraversalContext<Domain<vector<u16, allocator<u16>>>>;

pub type InitTraversalContextFuzzBinopOpDomain =
    InitTraversalContext<Domain<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>;

pub type InitTraversalContextI32 =
    InitTraversalContext<AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>>;

pub type InitTraversalContextU8ElementOfImpl = InitTraversalContext<ElementOfImpl<vector<u8, allocator<u8>>>>;

pub type InitTraversalContextU16ElementOfImpl = InitTraversalContext<ElementOfImpl<vector<u16, allocator<u16>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContextGenericKind {
    pub base: TraversalContext<ElementOfImplGenericKind>,
}

impl InitTraversalContextGenericKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: PassthroughTag<ElementOfImplGenericKind>) -> Self {
        Self { base: TraversalContext::with_state(p1, p2) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TraversalContext::destroy(this as *mut TraversalContext<ElementOfImplGenericKind>);
    }

    #[inline]
    pub unsafe fn passthrough(ret: *mut Self, other: *const InitTraversalContext<UntypedDomainConcept>) {
        *ret = Self::new(
            TraversalContext::state(other as *const TraversalContext<UntypedDomainConcept>),
            PassthroughTag::<ElementOfImplGenericKind> { _empty: 0, _of: PhantomData },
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
    pub unsafe fn new_traversal_state(p1: *mut TraversalState, p2: PassthroughTag<ElementOfImplWasmOpcode>) -> Self {
        Self { base: TraversalContext::with_state(p1, p2) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TraversalContext::destroy(this as *mut TraversalContext<ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn passthrough(ret: *mut Self, other: *const InitTraversalContext<UntypedDomainConcept>) {
        *ret = Self::new_traversal_state(
            TraversalContext::state(other as *const TraversalContext<UntypedDomainConcept>),
            PassthroughTag::<ElementOfImplWasmOpcode> { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn new<OtherDomain: Copy>(other: *const InitTraversalContext<OtherDomain>) -> Self {
        let mut this = Self { base: TraversalContext::new(other as *const TraversalContext<OtherDomain>) };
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

pub type InitTraversalContextFuzzBinopOpFilterImpl =
    InitTraversalContext<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>;

pub type InitTraversalContextValue =
    InitTraversalContext<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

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

impl<OtherDomain: Copy, DomainType: Copy> NewWithOther<OtherDomain> for InitTraversalContext<DomainType> {
    #[inline(always)]
    unsafe fn new(other: *const InitTraversalContext<OtherDomain>) -> Self {
        InitTraversalContext::<DomainType>::new::<OtherDomain>(other)
    }
}

impl<OtherDomain: Copy> NewWithOther<OtherDomain> for InitTraversalContextWasmOpcode {
    #[inline(always)]
    unsafe fn new(other: *const InitTraversalContext<OtherDomain>) -> Self {
        InitTraversalContextWasmOpcode::new::<OtherDomain>(other)
    }
}
