// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, SyntaxChecker_Impl};
use crate::experimental::redline::copies::lib::__hash_table::{
    __bucket_list_deallocator_287b, __bucket_list_deallocator_2f14, __bucket_list_deallocator_3443,
    __bucket_list_deallocator_3537, __bucket_list_deallocator_b972, __bucket_list_deallocator_bb7c,
    __bucket_list_deallocator_e9db, __hash_node_2135, __hash_node_5706, __hash_node_Statement_ptr_void_ptr,
    __hash_node_b13c, __hash_node_base_022f, __hash_node_base_04d4, __hash_node_base_7f0f, __hash_node_base_95dd,
    __hash_node_base_b30a, __hash_node_base_da79, __hash_node_bf56, __hash_node_const_Identifier_ptr_void_ptr,
    __hash_node_destructor_05f0, __hash_node_destructor_4c6e, __hash_node_destructor_5682, __hash_node_destructor_76f7,
    __hash_node_destructor_b018, __hash_node_destructor_d647, __hash_node_destructor_d7b8,
};
use crate::experimental::redline::copies::lib::__memory::allocator_destructor::{
    __allocator_destructor_allocator_Binding, __allocator_destructor_allocator_Scope,
    __allocator_destructor_allocator_vector_ArgSpec,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __to_address_29e8, __to_address_329c, __to_address_3489, __to_address_7a63, __to_address_a510,
    __to_address_atomic_usize, __to_address_f51d,
};
use crate::experimental::redline::copies::lib::__memory::unique_temporary_buffer::{
    __temporary_buffer_deleter_pair_Slot_Statement_ptr, __temporary_buffer_deleter_u32,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_node_2050, __tree_node_2f8d, __tree_node_39d4, __tree_node_3dba, __tree_node_87f1, __tree_node_a8e6,
    __tree_node_baff, __tree_node_destructor_1962, __tree_node_destructor_2710, __tree_node_destructor_50ad,
    __tree_node_destructor_60b2, __tree_node_destructor_9eae, __tree_node_destructor_aefc, __tree_node_destructor_c2d7,
    __tree_node_destructor_d0ff, __tree_node_f73e,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::copies::lib::__vector::vector::{vector_ArgSpec, vector_Statement_ptr};
use crate::experimental::redline::copies::lib::tuple::{tuple_96ed, tuple_b298};
use crate::experimental::redline::core_::adaptive_selector::{
    AdaptiveSelector_Generator, AdaptiveSelector_Generator_Settings, AdaptiveSelector_Generator_vtable,
    AdaptiveSelector_Mutator, AdaptiveSelector_Mutator_Settings, AdaptiveSelector_Mutator_vtable,
};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{
    Selector_Generator, Selector_Generator_vtable, Selector_Mutator, Selector_Mutator_vtable, Selector_const_Program,
    Selector_const_Program_vtable,
};
use crate::experimental::redline::core_::weighted_selector::{
    WeightedSelector_Generator, WeightedSelector_Generator_vtable, WeightedSelector_Mutator,
    WeightedSelector_Mutator_vtable,
};
use crate::experimental::redline::corpus::corpus::{
    Corpus, ProductiveSeeds, ProductiveSeeds_vtable, RarityPartners, RarityPartners_vtable, RaritySeeds,
    RaritySeeds_vtable, RarityState_Params, RecencySeeds, RecencySeeds_vtable, TournamentSeeds, TournamentSeeds_vtable,
    UniformPartners, UniformPartners_vtable, UniformSeeds, UniformSeeds_vtable,
};
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::experimental::redline::engine::amplifier::{
    AmplifyStrategy, AmplifyStrategy_vtable, FlagsStrategy, FlagsStrategy_Settings, FlagsStrategy_vtable, NoneStrategy,
    NoneStrategy_vtable,
};
use crate::experimental::redline::engine::fuzzer::{Fuzzer, Worker};
use crate::experimental::redline::exec::coverage::CoverageMap;
use crate::experimental::redline::exec::reprl::{DataChannel, ReprlChild};
use crate::experimental::redline::exec::runner::ScriptRunner;
use crate::experimental::redline::fast::scope::{Binding, Scope, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet, Generator_vtable};
use crate::experimental::redline::generators::generators::{FnGenerator, FnGenerator_vtable};
use crate::experimental::redline::minimizer::minimizer::{
    DataflowReducer, DataflowReducer_vtable, ExpressionSimplifier, ExpressionSimplifier_vtable, ListTrimmer,
    ListTrimmer_vtable, Minimizer, MinimizerOptions, Reducer, Reducer_vtable, StatementRemover,
    StatementRemover_vtable, Truncator, Truncator_vtable, Unwrapper, Unwrapper_vtable,
};
use crate::experimental::redline::mutators::explore::{ExploreMutator, ExploreMutator_vtable};
use crate::experimental::redline::mutators::mutator::{Mutator, MutatorSet, Mutator_vtable};
use crate::experimental::redline::mutators::mutators::{
    CallMutator, CallMutator_vtable, CombineMutator, CombineMutator_vtable, DuplicateMutator, DuplicateMutator_vtable,
    ExpressionMutator, ExpressionMutator_vtable, InputMutator, InputMutator_vtable, InsertMutator,
    InsertMutator_vtable, OperationMutator, OperationMutator_vtable, RemoveMutator, RemoveMutator_vtable,
    ReorderMutator, ReorderMutator_vtable, SpliceMutator, SpliceMutator_vtable, WrapMutator, WrapMutator_vtable,
};
use crate::experimental::redline::mutators::probing::{ProbingMutator, ProbingMutator_vtable};
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{__unique_ptr_array_bounds_stateless, unique_ptr_23fa, unique_ptr_string_ptr_7010};
use crate::lib::__tree::__tree_node_string_void_ptr;
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__hash_table::{__hash_node_425e, __hash_node_base_8948};
use crate::src::copies::lib::__memory::pointer_traits::__to_address_0ffb;
use crate::src::copies::lib::__vector::vector::vector_pair_string_f64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CallMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CombineMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DataflowReducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DuplicateMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExpressionMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExpressionSimplifier {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FlagsStrategy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FnGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InputMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InsertMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ListTrimmer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_NoneStrategy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_OperationMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ProductiveSeeds {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RarityPartners {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RaritySeeds {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RecencySeeds {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RemoveMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ReorderMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SpliceMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StatementRemover {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TournamentSeeds {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Truncator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_UniformPartners {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_UniformSeeds {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Unwrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WrapMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AdaptiveSelector_Generator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AdaptiveSelector_Mutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AmplifyStrategy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Corpus {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CoverageMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DataChannel {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Environment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExploreMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FeatureWeights {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Generator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GeneratorSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Minimizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Mutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_MutatorSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ProbingMutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Program {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Reducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ReprlChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ScriptRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Selector_const_Program {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Selector_Generator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Selector_Mutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Impl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SyntaxChecker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WeightedSelector_Generator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WeightedSelector_Mutator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Worker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ScopeAnalysis {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Tree {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_5f6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_7cb9 {
    pub _empty: u8,
}

impl default_delete_AmplifyStrategy {
    #[inline]
    pub unsafe fn new_FlagsStrategy_0(p1: default_delete_FlagsStrategy) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_NoneStrategy_0(p1: default_delete_NoneStrategy) -> Self { Self { _empty: 0 } }
}

impl default_delete_Generator {
    #[inline]
    pub unsafe fn new_FnGenerator_0(p1: default_delete_FnGenerator) -> Self { Self { _empty: 0 } }
}

impl default_delete_Mutator {
    #[inline]
    pub unsafe fn new_CallMutator_0(p1: default_delete_CallMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_CombineMutator_0(p1: default_delete_CombineMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_DuplicateMutator_0(p1: default_delete_DuplicateMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExpressionMutator_0(p1: default_delete_ExpressionMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_InputMutator_0(p1: default_delete_InputMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_InsertMutator_0(p1: default_delete_InsertMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_OperationMutator_0(p1: default_delete_OperationMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RemoveMutator_0(p1: default_delete_RemoveMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ReorderMutator_0(p1: default_delete_ReorderMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_SpliceMutator_0(p1: default_delete_SpliceMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_WrapMutator_0(p1: default_delete_WrapMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExploreMutator_0(p1: default_delete_ExploreMutator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ProbingMutator_0(p1: default_delete_ProbingMutator) -> Self { Self { _empty: 0 } }
}

impl default_delete_Reducer {
    #[inline]
    pub unsafe fn new_DataflowReducer_0(p1: default_delete_DataflowReducer) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExpressionSimplifier_0(p1: default_delete_ExpressionSimplifier) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ListTrimmer_0(p1: default_delete_ListTrimmer) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_StatementRemover_0(p1: default_delete_StatementRemover) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Truncator_0(p1: default_delete_Truncator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Unwrapper_0(p1: default_delete_Unwrapper) -> Self { Self { _empty: 0 } }
}

impl default_delete_Selector_const_Program {
    #[inline]
    pub unsafe fn new_ProductiveSeeds_0(p1: default_delete_ProductiveSeeds) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RarityPartners_0(p1: default_delete_RarityPartners) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RaritySeeds_0(p1: default_delete_RaritySeeds) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RecencySeeds_0(p1: default_delete_RecencySeeds) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TournamentSeeds_0(p1: default_delete_TournamentSeeds) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_UniformPartners_0(p1: default_delete_UniformPartners) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_UniformSeeds_0(p1: default_delete_UniformSeeds) -> Self { Self { _empty: 0 } }
}

impl default_delete_Selector_Generator {
    #[inline]
    pub unsafe fn new_AdaptiveSelector_Generator_0(p1: default_delete_AdaptiveSelector_Generator) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_WeightedSelector_Generator_0(p1: default_delete_WeightedSelector_Generator) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_Selector_Mutator {
    #[inline]
    pub unsafe fn new_AdaptiveSelector_Mutator_0(p1: default_delete_AdaptiveSelector_Mutator) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_WeightedSelector_Mutator_0(p1: default_delete_WeightedSelector_Mutator) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_CallMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CallMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CombineMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CombineMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CombineMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DataflowReducer {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DataflowReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DataflowReducer_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DuplicateMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DuplicateMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DuplicateMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExpressionMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExpressionMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExpressionSimplifier {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExpressionSimplifier) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionSimplifier_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FlagsStrategy {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FlagsStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FlagsStrategy_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FnGenerator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FnGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FnGenerator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_InputMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InputMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InputMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_InsertMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InsertMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InsertMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ListTrimmer {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ListTrimmer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListTrimmer_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_NoneStrategy {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut NoneStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NoneStrategy_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_OperationMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut OperationMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OperationMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ProductiveSeeds {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ProductiveSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProductiveSeeds_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_RarityPartners {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RarityPartners) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RarityPartners_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_RaritySeeds {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RaritySeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RaritySeeds_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_RecencySeeds {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RecencySeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RecencySeeds_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_RemoveMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RemoveMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RemoveMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ReorderMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ReorderMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReorderMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SpliceMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SpliceMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpliceMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StatementRemover {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StatementRemover) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatementRemover_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TournamentSeeds {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TournamentSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TournamentSeeds_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Truncator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Truncator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Truncator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_UniformPartners {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut UniformPartners) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UniformPartners_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_UniformSeeds {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut UniformSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UniformSeeds_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Unwrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Unwrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Unwrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_WrapMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WrapMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WrapMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AdaptiveSelector_Generator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AdaptiveSelector_Generator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AdaptiveSelector_Mutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AdaptiveSelector_Mutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AmplifyStrategy {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AmplifyStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AmplifyStrategy_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Corpus {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Corpus) {
        if !__ptr.is_null() {
            Corpus::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_CoverageMap {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CoverageMap) {
        if !__ptr.is_null() {
            CoverageMap::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_DataChannel {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DataChannel) {
        if !__ptr.is_null() {
            DataChannel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Environment {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Environment) {
        if !__ptr.is_null() {
            Environment::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_ExploreMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExploreMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExploreMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FeatureWeights {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FeatureWeights) {
        if !__ptr.is_null() {
            FeatureWeights::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Generator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Generator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Generator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GeneratorSet {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GeneratorSet) {
        if !__ptr.is_null() {
            GeneratorSet::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Minimizer {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Minimizer) {
        if !__ptr.is_null() {
            Minimizer::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Mutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Mutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Mutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_MutatorSet {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut MutatorSet) {
        if !__ptr.is_null() {
            MutatorSet::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_ProbingMutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ProbingMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProbingMutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Program {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Program) {
        if !__ptr.is_null() {
            Program::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Reducer {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Reducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Reducer_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ReprlChild {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ReprlChild) {
        if !__ptr.is_null() {
            ReprlChild::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_ScriptRunner {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ScriptRunner) {
        if !__ptr.is_null() {
            ScriptRunner::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Selector_const_Program {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Selector_const_Program) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Selector_const_Program_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Selector_Generator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Selector_Generator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Selector_Generator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Selector_Mutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Selector_Mutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Selector_Mutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Impl {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SyntaxChecker_Impl) {
        if !__ptr.is_null() {
            SyntaxChecker_Impl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_SyntaxChecker {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SyntaxChecker) {
        if !__ptr.is_null() {
            SyntaxChecker::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_WeightedSelector_Generator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WeightedSelector_Generator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WeightedSelector_Generator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WeightedSelector_Mutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WeightedSelector_Mutator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Worker {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Worker) {
        if !__ptr.is_null() {
            Worker::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_ScopeAnalysis {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ScopeAnalysis) {
        if !__ptr.is_null() {
            ScopeAnalysis::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Tree {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Tree) {
        if !__ptr.is_null() {
            Tree::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_5f6b {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut tuple_b298) {
        if !__ptr.is_null() {
            tuple_b298::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_7cb9 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut tuple_96ed) {
        if !__ptr.is_null() {
            tuple_96ed::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_atomic_usize_array {
    pub _empty: u8,
}

impl default_delete_atomic_usize_array {
    #[inline]
    pub unsafe fn call_atomic_usize_0(self, __ptr: *mut atomic_usize) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CallMutator {
    pub __ptr_: *mut CallMutator,
}

impl rt::Destroy for unique_ptr_CallMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallMutator) { unique_ptr_CallMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CombineMutator {
    pub __ptr_: *mut CombineMutator,
}

impl rt::Destroy for unique_ptr_CombineMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CombineMutator) { unique_ptr_CombineMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DataflowReducer {
    pub __ptr_: *mut DataflowReducer,
}

impl rt::Destroy for unique_ptr_DataflowReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DataflowReducer) { unique_ptr_DataflowReducer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DuplicateMutator {
    pub __ptr_: *mut DuplicateMutator,
}

impl rt::Destroy for unique_ptr_DuplicateMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DuplicateMutator) { unique_ptr_DuplicateMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExpressionMutator {
    pub __ptr_: *mut ExpressionMutator,
}

impl rt::Destroy for unique_ptr_ExpressionMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExpressionMutator) { unique_ptr_ExpressionMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExpressionSimplifier {
    pub __ptr_: *mut ExpressionSimplifier,
}

impl rt::Destroy for unique_ptr_ExpressionSimplifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExpressionSimplifier) { unique_ptr_ExpressionSimplifier::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FlagsStrategy {
    pub __ptr_: *mut FlagsStrategy,
}

impl rt::Destroy for unique_ptr_FlagsStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FlagsStrategy) { unique_ptr_FlagsStrategy::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FnGenerator {
    pub __ptr_: *mut FnGenerator,
}

impl rt::Destroy for unique_ptr_FnGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FnGenerator) { unique_ptr_FnGenerator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InputMutator {
    pub __ptr_: *mut InputMutator,
}

impl rt::Destroy for unique_ptr_InputMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InputMutator) { unique_ptr_InputMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InsertMutator {
    pub __ptr_: *mut InsertMutator,
}

impl rt::Destroy for unique_ptr_InsertMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InsertMutator) { unique_ptr_InsertMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ListTrimmer {
    pub __ptr_: *mut ListTrimmer,
}

impl rt::Destroy for unique_ptr_ListTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ListTrimmer) { unique_ptr_ListTrimmer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_NoneStrategy {
    pub __ptr_: *mut NoneStrategy,
}

impl rt::Destroy for unique_ptr_NoneStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NoneStrategy) { unique_ptr_NoneStrategy::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_OperationMutator {
    pub __ptr_: *mut OperationMutator,
}

impl rt::Destroy for unique_ptr_OperationMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OperationMutator) { unique_ptr_OperationMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ProductiveSeeds {
    pub __ptr_: *mut ProductiveSeeds,
}

impl rt::Destroy for unique_ptr_ProductiveSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProductiveSeeds) { unique_ptr_ProductiveSeeds::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RarityPartners {
    pub __ptr_: *mut RarityPartners,
}

impl rt::Destroy for unique_ptr_RarityPartners {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RarityPartners) { unique_ptr_RarityPartners::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RaritySeeds {
    pub __ptr_: *mut RaritySeeds,
}

impl rt::Destroy for unique_ptr_RaritySeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RaritySeeds) { unique_ptr_RaritySeeds::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RecencySeeds {
    pub __ptr_: *mut RecencySeeds,
}

impl rt::Destroy for unique_ptr_RecencySeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RecencySeeds) { unique_ptr_RecencySeeds::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RemoveMutator {
    pub __ptr_: *mut RemoveMutator,
}

impl rt::Destroy for unique_ptr_RemoveMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RemoveMutator) { unique_ptr_RemoveMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ReorderMutator {
    pub __ptr_: *mut ReorderMutator,
}

impl rt::Destroy for unique_ptr_ReorderMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReorderMutator) { unique_ptr_ReorderMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SpliceMutator {
    pub __ptr_: *mut SpliceMutator,
}

impl rt::Destroy for unique_ptr_SpliceMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SpliceMutator) { unique_ptr_SpliceMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StatementRemover {
    pub __ptr_: *mut StatementRemover,
}

impl rt::Destroy for unique_ptr_StatementRemover {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StatementRemover) { unique_ptr_StatementRemover::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TournamentSeeds {
    pub __ptr_: *mut TournamentSeeds,
}

impl rt::Destroy for unique_ptr_TournamentSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TournamentSeeds) { unique_ptr_TournamentSeeds::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Truncator {
    pub __ptr_: *mut Truncator,
}

impl rt::Destroy for unique_ptr_Truncator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Truncator) { unique_ptr_Truncator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_UniformPartners {
    pub __ptr_: *mut UniformPartners,
}

impl rt::Destroy for unique_ptr_UniformPartners {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UniformPartners) { unique_ptr_UniformPartners::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_UniformSeeds {
    pub __ptr_: *mut UniformSeeds,
}

impl rt::Destroy for unique_ptr_UniformSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UniformSeeds) { unique_ptr_UniformSeeds::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Unwrapper {
    pub __ptr_: *mut Unwrapper,
}

impl rt::Destroy for unique_ptr_Unwrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Unwrapper) { unique_ptr_Unwrapper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WrapMutator {
    pub __ptr_: *mut WrapMutator,
}

impl rt::Destroy for unique_ptr_WrapMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WrapMutator) { unique_ptr_WrapMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AdaptiveSelector_Generator {
    pub __ptr_: *mut AdaptiveSelector_Generator,
}

impl rt::Destroy for unique_ptr_AdaptiveSelector_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AdaptiveSelector_Generator) {
        unique_ptr_AdaptiveSelector_Generator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AdaptiveSelector_Mutator {
    pub __ptr_: *mut AdaptiveSelector_Mutator,
}

impl rt::Destroy for unique_ptr_AdaptiveSelector_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AdaptiveSelector_Mutator) {
        unique_ptr_AdaptiveSelector_Mutator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AmplifyStrategy {
    pub __ptr_: *mut AmplifyStrategy,
}

impl rt::Destroy for unique_ptr_AmplifyStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AmplifyStrategy) { unique_ptr_AmplifyStrategy::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Corpus {
    pub __ptr_: *mut Corpus,
}

impl rt::Destroy for unique_ptr_Corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Corpus) { unique_ptr_Corpus::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CoverageMap {
    pub __ptr_: *mut CoverageMap,
}

impl rt::Destroy for unique_ptr_CoverageMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CoverageMap) { unique_ptr_CoverageMap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DataChannel {
    pub __ptr_: *mut DataChannel,
}

impl rt::Destroy for unique_ptr_DataChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DataChannel) { unique_ptr_DataChannel::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Environment {
    pub __ptr_: *mut Environment,
}

impl rt::Destroy for unique_ptr_Environment {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Environment) { unique_ptr_Environment::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExploreMutator {
    pub __ptr_: *mut ExploreMutator,
}

impl rt::Destroy for unique_ptr_ExploreMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExploreMutator) { unique_ptr_ExploreMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FeatureWeights {
    pub __ptr_: *mut FeatureWeights,
}

impl rt::Destroy for unique_ptr_FeatureWeights {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FeatureWeights) { unique_ptr_FeatureWeights::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Generator {
    pub __ptr_: *mut Generator,
}

impl rt::Destroy for unique_ptr_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Generator) { unique_ptr_Generator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GeneratorSet {
    pub __ptr_: *mut GeneratorSet,
}

impl rt::Destroy for unique_ptr_GeneratorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GeneratorSet) { unique_ptr_GeneratorSet::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Minimizer {
    pub __ptr_: *mut Minimizer,
}

impl rt::Destroy for unique_ptr_Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Minimizer) { unique_ptr_Minimizer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Mutator {
    pub __ptr_: *mut Mutator,
}

impl rt::Destroy for unique_ptr_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Mutator) { unique_ptr_Mutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_MutatorSet {
    pub __ptr_: *mut MutatorSet,
}

impl rt::Destroy for unique_ptr_MutatorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MutatorSet) { unique_ptr_MutatorSet::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ProbingMutator {
    pub __ptr_: *mut ProbingMutator,
}

impl rt::Destroy for unique_ptr_ProbingMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProbingMutator) { unique_ptr_ProbingMutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Program {
    pub __ptr_: *mut Program,
}

impl rt::Destroy for unique_ptr_Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Program) { unique_ptr_Program::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Reducer {
    pub __ptr_: *mut Reducer,
}

impl rt::Destroy for unique_ptr_Reducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Reducer) { unique_ptr_Reducer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ReprlChild {
    pub __ptr_: *mut ReprlChild,
}

impl rt::Destroy for unique_ptr_ReprlChild {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReprlChild) { unique_ptr_ReprlChild::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ScriptRunner {
    pub __ptr_: *mut ScriptRunner,
}

impl rt::Destroy for unique_ptr_ScriptRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScriptRunner) { unique_ptr_ScriptRunner::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Selector_const_Program {
    pub __ptr_: *mut Selector_const_Program,
}

impl rt::Destroy for unique_ptr_Selector_const_Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Selector_const_Program) { unique_ptr_Selector_const_Program::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Selector_Generator {
    pub __ptr_: *mut Selector_Generator,
}

impl rt::Destroy for unique_ptr_Selector_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Selector_Generator) { unique_ptr_Selector_Generator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Selector_Mutator {
    pub __ptr_: *mut Selector_Mutator,
}

impl rt::Destroy for unique_ptr_Selector_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Selector_Mutator) { unique_ptr_Selector_Mutator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SyntaxChecker {
    pub __ptr_: *mut SyntaxChecker,
}

impl rt::Destroy for unique_ptr_SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SyntaxChecker) { unique_ptr_SyntaxChecker::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Impl {
    pub __ptr_: *mut SyntaxChecker_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WeightedSelector_Generator {
    pub __ptr_: *mut WeightedSelector_Generator,
}

impl rt::Destroy for unique_ptr_WeightedSelector_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeightedSelector_Generator) {
        unique_ptr_WeightedSelector_Generator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WeightedSelector_Mutator {
    pub __ptr_: *mut WeightedSelector_Mutator,
}

impl rt::Destroy for unique_ptr_WeightedSelector_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeightedSelector_Mutator) {
        unique_ptr_WeightedSelector_Mutator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Worker {
    pub __ptr_: *mut Worker,
}

impl rt::Destroy for unique_ptr_Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Worker) { unique_ptr_Worker::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Binding_ptr_6dc5 {
    pub __ptr_: *mut Binding,
    pub __deleter_: __allocator_destructor_allocator_Binding,
}

impl rt::Destroy for unique_ptr_Binding_ptr_6dc5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Binding_ptr_6dc5) { unique_ptr_Binding_ptr_6dc5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Scope_ptr_4bc0 {
    pub __ptr_: *mut Scope,
    pub __deleter_: __allocator_destructor_allocator_Scope,
}

impl rt::Destroy for unique_ptr_Scope_ptr_4bc0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Scope_ptr_4bc0) { unique_ptr_Scope_ptr_4bc0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ScopeAnalysis {
    pub __ptr_: *mut ScopeAnalysis,
}

impl rt::Destroy for unique_ptr_ScopeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScopeAnalysis) { unique_ptr_ScopeAnalysis::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Tree {
    pub __ptr_: *mut Tree,
}

impl rt::Destroy for unique_ptr_Tree {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Tree) { unique_ptr_Tree::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_63d1 {
    pub __ptr_: *mut __hash_node_const_Identifier_ptr_void_ptr,
    pub __deleter_: __hash_node_destructor_d7b8,
}

impl rt::Destroy for unique_ptr_63d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_63d1) { unique_ptr_63d1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9e5e {
    pub __ptr_: *mut __hash_node_Statement_ptr_void_ptr,
    pub __deleter_: __hash_node_destructor_5682,
}

impl rt::Destroy for unique_ptr_9e5e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9e5e) { unique_ptr_9e5e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5867 {
    pub __ptr_: *mut __hash_node_2135,
    pub __deleter_: __hash_node_destructor_76f7,
}

impl rt::Destroy for unique_ptr_5867 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5867) { unique_ptr_5867::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9338 {
    pub __ptr_: *mut __hash_node_bf56,
    pub __deleter_: __hash_node_destructor_d647,
}

impl rt::Destroy for unique_ptr_9338 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9338) { unique_ptr_9338::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a91a {
    pub __ptr_: *mut __hash_node_425e,
    pub __deleter_: __hash_node_destructor_b018,
}

impl rt::Destroy for unique_ptr_a91a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a91a) { unique_ptr_a91a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_dc03 {
    pub __ptr_: *mut __hash_node_b13c,
    pub __deleter_: __hash_node_destructor_4c6e,
}

impl rt::Destroy for unique_ptr_dc03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dc03) { unique_ptr_dc03::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_523b {
    pub __ptr_: *mut __hash_node_5706,
    pub __deleter_: __hash_node_destructor_05f0,
}

impl rt::Destroy for unique_ptr_523b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_523b) { unique_ptr_523b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6a19 {
    pub __ptr_: *mut __tree_node_3dba,
    pub __deleter_: __tree_node_destructor_2710,
}

impl rt::Destroy for unique_ptr_6a19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6a19) { unique_ptr_6a19::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_75e2 {
    pub __ptr_: *mut __tree_node_a8e6,
    pub __deleter_: __tree_node_destructor_c2d7,
}

impl rt::Destroy for unique_ptr_75e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_75e2) { unique_ptr_75e2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f24d {
    pub __ptr_: *mut __tree_node_39d4,
    pub __deleter_: __tree_node_destructor_50ad,
}

impl rt::Destroy for unique_ptr_f24d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f24d) { unique_ptr_f24d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_67ba {
    pub __ptr_: *mut __tree_node_baff,
    pub __deleter_: __tree_node_destructor_9eae,
}

impl rt::Destroy for unique_ptr_67ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_67ba) { unique_ptr_67ba::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c19f {
    pub __ptr_: *mut __tree_node_2050,
    pub __deleter_: __tree_node_destructor_1962,
}

impl rt::Destroy for unique_ptr_c19f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c19f) { unique_ptr_c19f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4fde {
    pub __ptr_: *mut __tree_node_f73e,
    pub __deleter_: __tree_node_destructor_60b2,
}

impl rt::Destroy for unique_ptr_4fde {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4fde) { unique_ptr_4fde::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b877 {
    pub __ptr_: *mut __tree_node_87f1,
    pub __deleter_: __tree_node_destructor_d0ff,
}

impl rt::Destroy for unique_ptr_b877 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b877) { unique_ptr_b877::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a730 {
    pub __ptr_: *mut __tree_node_2f8d,
    pub __deleter_: __tree_node_destructor_aefc,
}

impl rt::Destroy for unique_ptr_a730 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a730) { unique_ptr_a730::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1363 {
    pub __ptr_: *mut pair_Slot_Statement_ptr,
    pub __deleter_: *mut __destruct_n,
}

impl rt::Destroy for unique_ptr_1363 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1363) { unique_ptr_1363::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_84a4 {
    pub __ptr_: *mut pair_Slot_Statement_ptr,
    pub __deleter_: __temporary_buffer_deleter_pair_Slot_Statement_ptr,
}

impl rt::Destroy for unique_ptr_84a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_84a4) { unique_ptr_84a4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1a9b {
    pub __ptr_: *mut tuple_b298,
}

impl rt::Destroy for unique_ptr_1a9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1a9b) { unique_ptr_1a9b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ebfa {
    pub __ptr_: *mut tuple_96ed,
}

impl rt::Destroy for unique_ptr_ebfa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ebfa) { unique_ptr_ebfa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c74d {
    pub __ptr_: *mut vector_ArgSpec,
    pub __deleter_: __allocator_destructor_allocator_vector_ArgSpec,
}

impl rt::Destroy for unique_ptr_c74d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c74d) { unique_ptr_c74d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_u32___destruct_n_ref {
    pub __ptr_: *mut u32,
    pub __deleter_: *mut __destruct_n,
}

impl rt::Destroy for unique_ptr_u32___destruct_n_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u32___destruct_n_ref) { unique_ptr_u32___destruct_n_ref::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_u32_181a {
    pub __ptr_: *mut u32,
    pub __deleter_: __temporary_buffer_deleter_u32,
}

impl rt::Destroy for unique_ptr_u32_181a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u32_181a) { unique_ptr_u32_181a::dtor(this) }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn new_default_delete_AmplifyStrategy_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<AmplifyStrategy>() }
    }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn new_default_delete_Corpus_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Corpus>() } }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn new_default_delete_CoverageMap_0() -> Self { Self { __ptr_: std::ptr::null_mut::<CoverageMap>() } }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn new_default_delete_DataChannel_0() -> Self { Self { __ptr_: std::ptr::null_mut::<DataChannel>() } }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn new_default_delete_Environment_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Environment>() } }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn new_default_delete_FeatureWeights_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<FeatureWeights>() }
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn new_default_delete_GeneratorSet_0() -> Self { Self { __ptr_: std::ptr::null_mut::<GeneratorSet>() } }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn new_default_delete_Minimizer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Minimizer>() } }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn new_default_delete_MutatorSet_0() -> Self { Self { __ptr_: std::ptr::null_mut::<MutatorSet>() } }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn new_default_delete_ReprlChild_0() -> Self { Self { __ptr_: std::ptr::null_mut::<ReprlChild>() } }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn new_default_delete_ScriptRunner_0() -> Self { Self { __ptr_: std::ptr::null_mut::<ScriptRunner>() } }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn new_c59b() -> Self { Self { __ptr_: std::ptr::null_mut::<Selector_const_Program>() } }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn new_dd77() -> Self { Self { __ptr_: std::ptr::null_mut::<Selector_Generator>() } }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn new_55cd() -> Self { Self { __ptr_: std::ptr::null_mut::<Selector_Mutator>() } }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn new_default_delete_SyntaxChecker_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<SyntaxChecker>() }
    }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn new_default_delete_ScopeAnalysis_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<ScopeAnalysis>() }
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn new_default_delete_Tree_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Tree>() } }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn new_9ffc() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<pair_Slot_Statement_ptr>(),
            __deleter_: __temporary_buffer_deleter_pair_Slot_Statement_ptr::new(),
        }
    }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn new___temporary_buffer_deleter_u32_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<u32>(), __deleter_: __temporary_buffer_deleter_u32::new() }
    }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn new_default_delete_AmplifyStrategy_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<AmplifyStrategy>() }
    }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn new_default_delete_CoverageMap_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<CoverageMap>() }
    }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn new_default_delete_DataChannel_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<DataChannel>() }
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn new_default_delete_Environment_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Environment>() }
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn new_default_delete_GeneratorSet_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<GeneratorSet>() }
    }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn new_default_delete_MutatorSet_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<MutatorSet>() }
    }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn new_default_delete_ReprlChild_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<ReprlChild>() }
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn new_default_delete_ScriptRunner_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<ScriptRunner>() }
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn new_8d6c(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Selector_const_Program>() }
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn new_f085(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<Selector_Generator>() } }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn new_f0f6(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<Selector_Mutator>() } }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn new_default_delete_Tree_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Tree>() }
    }
}

impl unique_ptr_CallMutator {
    #[inline]
    pub unsafe fn new_default_delete_CallMutator_0(__p: *mut CallMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CombineMutator {
    #[inline]
    pub unsafe fn new_default_delete_CombineMutator_0(__p: *mut CombineMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DataflowReducer {
    #[inline]
    pub unsafe fn new_default_delete_DataflowReducer_0(__p: *mut DataflowReducer) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DuplicateMutator {
    #[inline]
    pub unsafe fn new_5170(__p: *mut DuplicateMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExpressionMutator {
    #[inline]
    pub unsafe fn new_81c8(__p: *mut ExpressionMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExpressionSimplifier {
    #[inline]
    pub unsafe fn new_2a13(__p: *mut ExpressionSimplifier) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FlagsStrategy {
    #[inline]
    pub unsafe fn new_default_delete_FlagsStrategy_0(__p: *mut FlagsStrategy) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FnGenerator {
    #[inline]
    pub unsafe fn new_default_delete_FnGenerator_0(__p: *mut FnGenerator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_InputMutator {
    #[inline]
    pub unsafe fn new_default_delete_InputMutator_0(__p: *mut InputMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_InsertMutator {
    #[inline]
    pub unsafe fn new_default_delete_InsertMutator_0(__p: *mut InsertMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ListTrimmer {
    #[inline]
    pub unsafe fn new_default_delete_ListTrimmer_0(__p: *mut ListTrimmer) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_NoneStrategy {
    #[inline]
    pub unsafe fn new_default_delete_NoneStrategy_0(__p: *mut NoneStrategy) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_OperationMutator {
    #[inline]
    pub unsafe fn new_a762(__p: *mut OperationMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ProductiveSeeds {
    #[inline]
    pub unsafe fn new_default_delete_ProductiveSeeds_0(__p: *mut ProductiveSeeds) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RarityPartners {
    #[inline]
    pub unsafe fn new_default_delete_RarityPartners_0(__p: *mut RarityPartners) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RaritySeeds {
    #[inline]
    pub unsafe fn new_default_delete_RaritySeeds_0(__p: *mut RaritySeeds) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RecencySeeds {
    #[inline]
    pub unsafe fn new_default_delete_RecencySeeds_0(__p: *mut RecencySeeds) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RemoveMutator {
    #[inline]
    pub unsafe fn new_default_delete_RemoveMutator_0(__p: *mut RemoveMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ReorderMutator {
    #[inline]
    pub unsafe fn new_default_delete_ReorderMutator_0(__p: *mut ReorderMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SpliceMutator {
    #[inline]
    pub unsafe fn new_default_delete_SpliceMutator_0(__p: *mut SpliceMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StatementRemover {
    #[inline]
    pub unsafe fn new_9c09(__p: *mut StatementRemover) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TournamentSeeds {
    #[inline]
    pub unsafe fn new_default_delete_TournamentSeeds_0(__p: *mut TournamentSeeds) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Truncator {
    #[inline]
    pub unsafe fn new_default_delete_Truncator_0(__p: *mut Truncator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_UniformPartners {
    #[inline]
    pub unsafe fn new_default_delete_UniformPartners_0(__p: *mut UniformPartners) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_UniformSeeds {
    #[inline]
    pub unsafe fn new_default_delete_UniformSeeds_0(__p: *mut UniformSeeds) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Unwrapper {
    #[inline]
    pub unsafe fn new_default_delete_Unwrapper_0(__p: *mut Unwrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_WrapMutator {
    #[inline]
    pub unsafe fn new_default_delete_WrapMutator_0(__p: *mut WrapMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn new_cd7c(__p: *mut AdaptiveSelector_Generator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn new_bf53(__p: *mut AdaptiveSelector_Mutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn new_default_delete_Corpus_0_Corpus_ptr(__p: *mut Corpus) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn new_default_delete_CoverageMap_0_CoverageMap_ptr(__p: *mut CoverageMap) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn new_default_delete_DataChannel_0_DataChannel_ptr(__p: *mut DataChannel) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn new_default_delete_Environment_0_Environment_ptr(__p: *mut Environment) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_ExploreMutator {
    #[inline]
    pub unsafe fn new_default_delete_ExploreMutator_0(__p: *mut ExploreMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn new_default_delete_FeatureWeights_0_FeatureWeights_ptr(__p: *mut FeatureWeights) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn new_default_delete_GeneratorSet_0_GeneratorSet_ptr(__p: *mut GeneratorSet) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn new_default_delete_Minimizer_0_Minimizer_ptr(__p: *mut Minimizer) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn new_default_delete_MutatorSet_0_MutatorSet_ptr(__p: *mut MutatorSet) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ProbingMutator {
    #[inline]
    pub unsafe fn new_default_delete_ProbingMutator_0(__p: *mut ProbingMutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Program {
    #[inline]
    pub unsafe fn new_default_delete_Program_0(__p: *mut Program) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn new_default_delete_ReprlChild_0_ReprlChild_ptr(__p: *mut ReprlChild) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn new_default_delete_ScriptRunner_0_ScriptRunner_ptr(__p: *mut ScriptRunner) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn new_default_delete_SyntaxChecker_0_SyntaxChecker_ptr(__p: *mut SyntaxChecker) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_Impl {
    #[inline]
    pub unsafe fn new_default_delete_Impl_0(__p: *mut SyntaxChecker_Impl) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_WeightedSelector_Generator {
    #[inline]
    pub unsafe fn new_1abe(__p: *mut WeightedSelector_Generator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn new_80b9(__p: *mut WeightedSelector_Mutator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn new_default_delete_Worker_0(__p: *mut Worker) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn new_default_delete_ScopeAnalysis_0_ScopeAnalysis_ptr(__p: *mut ScopeAnalysis) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn new_default_delete_Tree_0_Tree_ptr(__p: *mut Tree) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1a9b {
    #[inline]
    pub unsafe fn new_adb3(__p: *mut tuple_b298) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ebfa {
    #[inline]
    pub unsafe fn new_8296(__p: *mut tuple_96ed) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1363 {
    #[inline]
    pub unsafe fn new___destruct_n_ref_0(__p: *mut pair_Slot_Statement_ptr, __d: *mut __destruct_n) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_u32___destruct_n_ref {
    #[inline]
    pub unsafe fn new___destruct_n_ref_0(__p: *mut u32, __d: *mut __destruct_n) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Binding_ptr_6dc5 {
    #[inline]
    pub unsafe fn new_d076(__p: *mut Binding, __d: __allocator_destructor_allocator_Binding) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Scope_ptr_4bc0 {
    #[inline]
    pub unsafe fn new_30c8(__p: *mut Scope, __d: __allocator_destructor_allocator_Scope) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn new_af38(
        __p: *mut __hash_node_const_Identifier_ptr_void_ptr,
        __d: __hash_node_destructor_d7b8,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn new_b20e(__p: *mut __hash_node_Statement_ptr_void_ptr, __d: __hash_node_destructor_5682) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn new_6516(__p: *mut __hash_node_2135, __d: __hash_node_destructor_76f7) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn new_f895(__p: *mut __hash_node_bf56, __d: __hash_node_destructor_d647) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn new_410b(__p: *mut __hash_node_425e, __d: __hash_node_destructor_b018) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn new_044b(__p: *mut __hash_node_b13c, __d: __hash_node_destructor_4c6e) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn new_4774(__p: *mut __hash_node_5706, __d: __hash_node_destructor_05f0) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn new_dac9(__p: *mut __tree_node_3dba, __d: __tree_node_destructor_2710) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn new_e755(__p: *mut __tree_node_a8e6, __d: __tree_node_destructor_c2d7) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn new_c89e(__p: *mut __tree_node_39d4, __d: __tree_node_destructor_50ad) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn new_261a(__p: *mut __tree_node_baff, __d: __tree_node_destructor_9eae) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn new_285a(__p: *mut __tree_node_2050, __d: __tree_node_destructor_1962) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn new_2e6f(__p: *mut __tree_node_f73e, __d: __tree_node_destructor_60b2) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn new_6d2b(__p: *mut __tree_node_87f1, __d: __tree_node_destructor_d0ff) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn new_b41a(__p: *mut __tree_node_2f8d, __d: __tree_node_destructor_aefc) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn new_1169(
        __p: *mut pair_Slot_Statement_ptr,
        __d: __temporary_buffer_deleter_pair_Slot_Statement_ptr,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn new_4b28(__p: *mut string, __d: __allocator_destructor_allocator_string) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_c74d {
    #[inline]
    pub unsafe fn new_c614(__p: *mut vector_ArgSpec, __d: __allocator_destructor_allocator_vector_ArgSpec) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn new___temporary_buffer_deleter_u32_0_u32_ptr(
        __p: *mut u32,
        __d: __temporary_buffer_deleter_u32,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn new_FlagsStrategy_0e08(__u: *mut unique_ptr_FlagsStrategy) -> Self {
        let this = Self { __ptr_: unique_ptr_FlagsStrategy::release(__u) as *mut AmplifyStrategy };
        _ = default_delete_AmplifyStrategy::new_FlagsStrategy_0(*unique_ptr_FlagsStrategy::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_NoneStrategy_02d7(__u: *mut unique_ptr_NoneStrategy) -> Self {
        let this = Self { __ptr_: unique_ptr_NoneStrategy::release(__u) as *mut AmplifyStrategy };
        _ = default_delete_AmplifyStrategy::new_NoneStrategy_0(*unique_ptr_NoneStrategy::get_deleter(__u));
        this
    }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn new_FnGenerator_658b(__u: *mut unique_ptr_FnGenerator) -> Self {
        let this = Self { __ptr_: unique_ptr_FnGenerator::release(__u) as *mut Generator };
        _ = default_delete_Generator::new_FnGenerator_0(*unique_ptr_FnGenerator::get_deleter(__u));
        this
    }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn new_CallMutator_8e20(__u: *mut unique_ptr_CallMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_CallMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_CallMutator_0(*unique_ptr_CallMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_CombineMutator_5568(__u: *mut unique_ptr_CombineMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_CombineMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_CombineMutator_0(*unique_ptr_CombineMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_DuplicateMutator_e06f(__u: *mut unique_ptr_DuplicateMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_DuplicateMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_DuplicateMutator_0(*unique_ptr_DuplicateMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6608(__u: *mut unique_ptr_ExpressionMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_ExpressionMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_ExpressionMutator_0(*unique_ptr_ExpressionMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_InputMutator_5e57(__u: *mut unique_ptr_InputMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_InputMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_InputMutator_0(*unique_ptr_InputMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_InsertMutator_39c4(__u: *mut unique_ptr_InsertMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_InsertMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_InsertMutator_0(*unique_ptr_InsertMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_OperationMutator_4104(__u: *mut unique_ptr_OperationMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_OperationMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_OperationMutator_0(*unique_ptr_OperationMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RemoveMutator_f7b2(__u: *mut unique_ptr_RemoveMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_RemoveMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_RemoveMutator_0(*unique_ptr_RemoveMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ReorderMutator_6aa5(__u: *mut unique_ptr_ReorderMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_ReorderMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_ReorderMutator_0(*unique_ptr_ReorderMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_SpliceMutator_df03(__u: *mut unique_ptr_SpliceMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_SpliceMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_SpliceMutator_0(*unique_ptr_SpliceMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_WrapMutator_db94(__u: *mut unique_ptr_WrapMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_WrapMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_WrapMutator_0(*unique_ptr_WrapMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ExploreMutator_fcbc(__u: *mut unique_ptr_ExploreMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_ExploreMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_ExploreMutator_0(*unique_ptr_ExploreMutator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ProbingMutator_8cbf(__u: *mut unique_ptr_ProbingMutator) -> Self {
        let this = Self { __ptr_: unique_ptr_ProbingMutator::release(__u) as *mut Mutator };
        _ = default_delete_Mutator::new_ProbingMutator_0(*unique_ptr_ProbingMutator::get_deleter(__u));
        this
    }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn new_DataflowReducer_6059(__u: *mut unique_ptr_DataflowReducer) -> Self {
        let this = Self { __ptr_: unique_ptr_DataflowReducer::release(__u) as *mut Reducer };
        _ = default_delete_Reducer::new_DataflowReducer_0(*unique_ptr_DataflowReducer::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ae59(__u: *mut unique_ptr_ExpressionSimplifier) -> Self {
        let this = Self { __ptr_: unique_ptr_ExpressionSimplifier::release(__u) as *mut Reducer };
        _ = default_delete_Reducer::new_ExpressionSimplifier_0(*unique_ptr_ExpressionSimplifier::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ListTrimmer_5a6d(__u: *mut unique_ptr_ListTrimmer) -> Self {
        let this = Self { __ptr_: unique_ptr_ListTrimmer::release(__u) as *mut Reducer };
        _ = default_delete_Reducer::new_ListTrimmer_0(*unique_ptr_ListTrimmer::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_StatementRemover_2497(__u: *mut unique_ptr_StatementRemover) -> Self {
        let this = Self { __ptr_: unique_ptr_StatementRemover::release(__u) as *mut Reducer };
        _ = default_delete_Reducer::new_StatementRemover_0(*unique_ptr_StatementRemover::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Truncator_9d01(__u: *mut unique_ptr_Truncator) -> Self {
        let this = Self { __ptr_: unique_ptr_Truncator::release(__u) as *mut Reducer };
        _ = default_delete_Reducer::new_Truncator_0(*unique_ptr_Truncator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Unwrapper_2001(__u: *mut unique_ptr_Unwrapper) -> Self {
        let this = Self { __ptr_: unique_ptr_Unwrapper::release(__u) as *mut Reducer };
        _ = default_delete_Reducer::new_Unwrapper_0(*unique_ptr_Unwrapper::get_deleter(__u));
        this
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn new_ProductiveSeeds_61d6(__u: *mut unique_ptr_ProductiveSeeds) -> Self {
        let this = Self { __ptr_: unique_ptr_ProductiveSeeds::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_ProductiveSeeds_0(*unique_ptr_ProductiveSeeds::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RarityPartners_1151(__u: *mut unique_ptr_RarityPartners) -> Self {
        let this = Self { __ptr_: unique_ptr_RarityPartners::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_RarityPartners_0(*unique_ptr_RarityPartners::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RaritySeeds_b9a3(__u: *mut unique_ptr_RaritySeeds) -> Self {
        let this = Self { __ptr_: unique_ptr_RaritySeeds::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_RaritySeeds_0(*unique_ptr_RaritySeeds::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RecencySeeds_b69c(__u: *mut unique_ptr_RecencySeeds) -> Self {
        let this = Self { __ptr_: unique_ptr_RecencySeeds::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_RecencySeeds_0(*unique_ptr_RecencySeeds::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TournamentSeeds_6505(__u: *mut unique_ptr_TournamentSeeds) -> Self {
        let this = Self { __ptr_: unique_ptr_TournamentSeeds::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_TournamentSeeds_0(*unique_ptr_TournamentSeeds::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_UniformPartners_4f25(__u: *mut unique_ptr_UniformPartners) -> Self {
        let this = Self { __ptr_: unique_ptr_UniformPartners::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_UniformPartners_0(*unique_ptr_UniformPartners::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_UniformSeeds_00fa(__u: *mut unique_ptr_UniformSeeds) -> Self {
        let this = Self { __ptr_: unique_ptr_UniformSeeds::release(__u) as *mut Selector_const_Program };
        _ = default_delete_Selector_const_Program::new_UniformSeeds_0(*unique_ptr_UniformSeeds::get_deleter(__u));
        this
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn new_23c6(__u: *mut unique_ptr_AdaptiveSelector_Generator) -> Self {
        let this = Self { __ptr_: unique_ptr_AdaptiveSelector_Generator::release(__u) as *mut Selector_Generator };
        _ = default_delete_Selector_Generator::new_AdaptiveSelector_Generator_0(
            *unique_ptr_AdaptiveSelector_Generator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_a4ea(__u: *mut unique_ptr_WeightedSelector_Generator) -> Self {
        let this = Self { __ptr_: unique_ptr_WeightedSelector_Generator::release(__u) as *mut Selector_Generator };
        _ = default_delete_Selector_Generator::new_WeightedSelector_Generator_0(
            *unique_ptr_WeightedSelector_Generator::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn new_4b93(__u: *mut unique_ptr_AdaptiveSelector_Mutator) -> Self {
        let this = Self { __ptr_: unique_ptr_AdaptiveSelector_Mutator::release(__u) as *mut Selector_Mutator };
        _ = default_delete_Selector_Mutator::new_AdaptiveSelector_Mutator_0(
            *unique_ptr_AdaptiveSelector_Mutator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b216(__u: *mut unique_ptr_WeightedSelector_Mutator) -> Self {
        let this = Self { __ptr_: unique_ptr_WeightedSelector_Mutator::release(__u) as *mut Selector_Mutator };
        _ = default_delete_Selector_Mutator::new_WeightedSelector_Mutator_0(
            *unique_ptr_WeightedSelector_Mutator::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        (*this).__deleter_ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        (*this).__deleter_ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_CallMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CallMutator>()); }
}

impl unique_ptr_CombineMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CombineMutator>()); }
}

impl unique_ptr_DataflowReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DataflowReducer>()); }
}

impl unique_ptr_DuplicateMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DuplicateMutator>()); }
}

impl unique_ptr_ExpressionMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExpressionMutator>()); }
}

impl unique_ptr_ExpressionSimplifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExpressionSimplifier>()); }
}

impl unique_ptr_FlagsStrategy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FlagsStrategy>()); }
}

impl unique_ptr_FnGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FnGenerator>()); }
}

impl unique_ptr_InputMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InputMutator>()); }
}

impl unique_ptr_InsertMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InsertMutator>()); }
}

impl unique_ptr_ListTrimmer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ListTrimmer>()); }
}

impl unique_ptr_NoneStrategy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<NoneStrategy>()); }
}

impl unique_ptr_OperationMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<OperationMutator>()); }
}

impl unique_ptr_ProductiveSeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ProductiveSeeds>()); }
}

impl unique_ptr_RarityPartners {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RarityPartners>()); }
}

impl unique_ptr_RaritySeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RaritySeeds>()); }
}

impl unique_ptr_RecencySeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RecencySeeds>()); }
}

impl unique_ptr_RemoveMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RemoveMutator>()); }
}

impl unique_ptr_ReorderMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ReorderMutator>()); }
}

impl unique_ptr_SpliceMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SpliceMutator>()); }
}

impl unique_ptr_StatementRemover {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StatementRemover>()); }
}

impl unique_ptr_TournamentSeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TournamentSeeds>()); }
}

impl unique_ptr_Truncator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Truncator>()); }
}

impl unique_ptr_UniformPartners {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<UniformPartners>()); }
}

impl unique_ptr_UniformSeeds {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<UniformSeeds>()); }
}

impl unique_ptr_Unwrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Unwrapper>()); }
}

impl unique_ptr_WrapMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WrapMutator>()); }
}

impl unique_ptr_AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AdaptiveSelector_Generator>()); }
}

impl unique_ptr_AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AdaptiveSelector_Mutator>()); }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AmplifyStrategy>()); }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Corpus>()); }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CoverageMap>()); }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DataChannel>()); }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Environment>()); }
}

impl unique_ptr_ExploreMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExploreMutator>()); }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FeatureWeights>()); }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Generator>()); }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GeneratorSet>()); }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Minimizer>()); }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Mutator>()); }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MutatorSet>()); }
}

impl unique_ptr_ProbingMutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ProbingMutator>()); }
}

impl unique_ptr_Program {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Program>()); }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Reducer>()); }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ReprlChild>()); }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ScriptRunner>()); }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Selector_const_Program>()); }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Selector_Generator>()); }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Selector_Mutator>()); }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SyntaxChecker>()); }
}

impl unique_ptr_Impl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SyntaxChecker_Impl>()); }
}

impl unique_ptr_WeightedSelector_Generator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WeightedSelector_Generator>()); }
}

impl unique_ptr_WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WeightedSelector_Mutator>()); }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Worker>()); }
}

impl unique_ptr_Binding_ptr_6dc5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Binding>()); }
}

impl unique_ptr_Scope_ptr_4bc0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Scope>()); }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ScopeAnalysis>()); }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Tree>()); }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_const_Identifier_ptr_void_ptr>());
    }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_Statement_ptr_void_ptr>());
    }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_2135>()); }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_bf56>()); }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_425e>()); }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_b13c>()); }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_5706>()); }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_3dba>()); }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_a8e6>()); }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_39d4>()); }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_baff>()); }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_2050>()); }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_f73e>()); }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_87f1>()); }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_2f8d>()); }
}

impl unique_ptr_1363 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<pair_Slot_Statement_ptr>()); }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<pair_Slot_Statement_ptr>()); }
}

impl unique_ptr_1a9b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<tuple_b298>()); }
}

impl unique_ptr_ebfa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<tuple_96ed>()); }
}

impl unique_ptr_c74d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<vector_ArgSpec>()); }
}

impl unique_ptr_u32___destruct_n_ref {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<u32>()); }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<u32>()); }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn op_deref_Corpus_ptr_0(self) -> *mut Corpus { self.__ptr_ }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn op_deref_CoverageMap_ptr_0(self) -> *mut CoverageMap { self.__ptr_ }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn op_deref_Environment_ptr_0(self) -> *mut Environment { self.__ptr_ }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn op_deref_GeneratorSet_ptr_0(self) -> *mut GeneratorSet { self.__ptr_ }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn op_deref_MutatorSet_ptr_0(self) -> *mut MutatorSet { self.__ptr_ }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn op_deref_ReprlChild_ptr_0(self) -> *mut ReprlChild { self.__ptr_ }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn op_deref_Selector_const_Program_ptr_0(self) -> *mut Selector_const_Program { self.__ptr_ }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn op_deref_Selector_Generator_ptr_0(self) -> *mut Selector_Generator { self.__ptr_ }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn op_deref_Selector_Mutator_ptr_0(self) -> *mut Selector_Mutator { self.__ptr_ }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn op_deref_ScopeAnalysis_ptr_0(self) -> *mut ScopeAnalysis { self.__ptr_ }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn op_deref_Tree_ptr_0(self) -> *mut Tree { self.__ptr_ }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn op_deref_0032(this: *const Self) -> *mut __hash_node_const_Identifier_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn op_deref_f908(this: *const Self) -> *mut __hash_node_Statement_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn op_deref_3b87(this: *const Self) -> *mut __hash_node_2135 { (*this).__ptr_ }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn op_deref_ae2e(this: *const Self) -> *mut __hash_node_bf56 { (*this).__ptr_ }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn op_deref_dd71(this: *const Self) -> *mut __hash_node_425e { (*this).__ptr_ }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn op_deref_13e4(this: *const Self) -> *mut __hash_node_b13c { (*this).__ptr_ }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn op_deref_bf31(this: *const Self) -> *mut __hash_node_5706 { (*this).__ptr_ }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn op_deref_0530(this: *const Self) -> *mut __tree_node_3dba { (*this).__ptr_ }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn op_deref_3139(this: *const Self) -> *mut __tree_node_a8e6 { (*this).__ptr_ }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn op_deref_465b(this: *const Self) -> *mut __tree_node_39d4 { (*this).__ptr_ }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn op_deref_d857(this: *const Self) -> *mut __tree_node_baff { (*this).__ptr_ }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn op_deref_15ee(this: *const Self) -> *mut __tree_node_2050 { (*this).__ptr_ }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn op_deref_03a4(this: *const Self) -> *mut __tree_node_f73e { (*this).__ptr_ }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn op_deref_bc90(this: *const Self) -> *mut __tree_node_87f1 { (*this).__ptr_ }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn op_deref_309b(this: *const Self) -> *mut __tree_node_2f8d { (*this).__ptr_ }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut AmplifyStrategy { self.__ptr_ }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Corpus { self.__ptr_ }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CoverageMap { self.__ptr_ }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DataChannel { self.__ptr_ }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Environment { self.__ptr_ }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut FeatureWeights { self.__ptr_ }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Generator { self.__ptr_ }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut GeneratorSet { self.__ptr_ }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Minimizer { self.__ptr_ }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Mutator { self.__ptr_ }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MutatorSet { self.__ptr_ }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Reducer { self.__ptr_ }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ReprlChild { self.__ptr_ }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ScriptRunner { self.__ptr_ }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Selector_const_Program { self.__ptr_ }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Selector_Generator { self.__ptr_ }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Selector_Mutator { self.__ptr_ }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SyntaxChecker { self.__ptr_ }
}

impl unique_ptr_Impl {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SyntaxChecker_Impl { self.__ptr_ }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Worker { self.__ptr_ }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ScopeAnalysis { self.__ptr_ }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Tree { self.__ptr_ }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_const_Identifier_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_Statement_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_2135 { (*this).__ptr_ }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_bf56 { (*this).__ptr_ }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_425e { (*this).__ptr_ }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_b13c { (*this).__ptr_ }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_5706 { (*this).__ptr_ }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __tree_node_string_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn get(self) -> *mut Environment { self.__ptr_ }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn get(self) -> *mut FeatureWeights { self.__ptr_ }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn get(self) -> *mut Generator { self.__ptr_ }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn get(self) -> *mut Mutator { self.__ptr_ }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn get(self) -> *mut Reducer { self.__ptr_ }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn get(self) -> *mut ScriptRunner { self.__ptr_ }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn get(self) -> *mut Selector_const_Program { self.__ptr_ }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn get(self) -> *mut SyntaxChecker { self.__ptr_ }
}

impl unique_ptr_Binding_ptr_6dc5 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut Binding { (*this).__ptr_ }
}

impl unique_ptr_Scope_ptr_4bc0 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut Scope { (*this).__ptr_ }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn get(self) -> *mut ScopeAnalysis { self.__ptr_ }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn get(self) -> *mut Tree { self.__ptr_ }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_const_Identifier_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_Statement_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_2135 { (*this).__ptr_ }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_bf56 { (*this).__ptr_ }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_425e { (*this).__ptr_ }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_b13c { (*this).__ptr_ }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_5706 { (*this).__ptr_ }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_3dba { (*this).__ptr_ }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_a8e6 { (*this).__ptr_ }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_39d4 { (*this).__ptr_ }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_baff { (*this).__ptr_ }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_2050 { (*this).__ptr_ }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_f73e { (*this).__ptr_ }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_87f1 { (*this).__ptr_ }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_2f8d { (*this).__ptr_ }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn get(self) -> *mut pair_Slot_Statement_ptr { self.__ptr_ }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn __Cr_get_const_e57ec(this: *const Self) -> *mut string { (*this).__ptr_ }
}

impl unique_ptr_1a9b {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_b298 { self.__ptr_ }
}

impl unique_ptr_ebfa {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_96ed { self.__ptr_ }
}

impl unique_ptr_c74d {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut vector_ArgSpec { (*this).__ptr_ }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn get(self) -> *mut u32 { self.__ptr_ }
}

impl unique_ptr_CallMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CallMutator {
        this as *mut default_delete_CallMutator
    }
}

impl unique_ptr_CombineMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CombineMutator {
        this as *mut default_delete_CombineMutator
    }
}

impl unique_ptr_DataflowReducer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DataflowReducer {
        this as *mut default_delete_DataflowReducer
    }
}

impl unique_ptr_DuplicateMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DuplicateMutator {
        this as *mut default_delete_DuplicateMutator
    }
}

impl unique_ptr_ExpressionMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExpressionMutator {
        this as *mut default_delete_ExpressionMutator
    }
}

impl unique_ptr_ExpressionSimplifier {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExpressionSimplifier {
        this as *mut default_delete_ExpressionSimplifier
    }
}

impl unique_ptr_FlagsStrategy {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FlagsStrategy {
        this as *mut default_delete_FlagsStrategy
    }
}

impl unique_ptr_FnGenerator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FnGenerator {
        this as *mut default_delete_FnGenerator
    }
}

impl unique_ptr_InputMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_InputMutator {
        this as *mut default_delete_InputMutator
    }
}

impl unique_ptr_InsertMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_InsertMutator {
        this as *mut default_delete_InsertMutator
    }
}

impl unique_ptr_ListTrimmer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ListTrimmer {
        this as *mut default_delete_ListTrimmer
    }
}

impl unique_ptr_NoneStrategy {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_NoneStrategy {
        this as *mut default_delete_NoneStrategy
    }
}

impl unique_ptr_OperationMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_OperationMutator {
        this as *mut default_delete_OperationMutator
    }
}

impl unique_ptr_ProductiveSeeds {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ProductiveSeeds {
        this as *mut default_delete_ProductiveSeeds
    }
}

impl unique_ptr_RarityPartners {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RarityPartners {
        this as *mut default_delete_RarityPartners
    }
}

impl unique_ptr_RaritySeeds {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RaritySeeds {
        this as *mut default_delete_RaritySeeds
    }
}

impl unique_ptr_RecencySeeds {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RecencySeeds {
        this as *mut default_delete_RecencySeeds
    }
}

impl unique_ptr_RemoveMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RemoveMutator {
        this as *mut default_delete_RemoveMutator
    }
}

impl unique_ptr_ReorderMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ReorderMutator {
        this as *mut default_delete_ReorderMutator
    }
}

impl unique_ptr_SpliceMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SpliceMutator {
        this as *mut default_delete_SpliceMutator
    }
}

impl unique_ptr_StatementRemover {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StatementRemover {
        this as *mut default_delete_StatementRemover
    }
}

impl unique_ptr_TournamentSeeds {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TournamentSeeds {
        this as *mut default_delete_TournamentSeeds
    }
}

impl unique_ptr_Truncator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Truncator {
        this as *mut default_delete_Truncator
    }
}

impl unique_ptr_UniformPartners {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_UniformPartners {
        this as *mut default_delete_UniformPartners
    }
}

impl unique_ptr_UniformSeeds {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_UniformSeeds {
        this as *mut default_delete_UniformSeeds
    }
}

impl unique_ptr_Unwrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Unwrapper {
        this as *mut default_delete_Unwrapper
    }
}

impl unique_ptr_WrapMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_WrapMutator {
        this as *mut default_delete_WrapMutator
    }
}

impl unique_ptr_AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AdaptiveSelector_Generator {
        this as *mut default_delete_AdaptiveSelector_Generator
    }
}

impl unique_ptr_AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AdaptiveSelector_Mutator {
        this as *mut default_delete_AdaptiveSelector_Mutator
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Environment {
        this as *mut default_delete_Environment
    }
}

impl unique_ptr_ExploreMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExploreMutator {
        this as *mut default_delete_ExploreMutator
    }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Generator {
        this as *mut default_delete_Generator
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GeneratorSet {
        this as *mut default_delete_GeneratorSet
    }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Mutator { this as *mut default_delete_Mutator }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_MutatorSet {
        this as *mut default_delete_MutatorSet
    }
}

impl unique_ptr_ProbingMutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ProbingMutator {
        this as *mut default_delete_ProbingMutator
    }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Reducer { this as *mut default_delete_Reducer }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ReprlChild {
        this as *mut default_delete_ReprlChild
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ScriptRunner {
        this as *mut default_delete_ScriptRunner
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Selector_const_Program {
        this as *mut default_delete_Selector_const_Program
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Selector_Generator {
        this as *mut default_delete_Selector_Generator
    }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Selector_Mutator {
        this as *mut default_delete_Selector_Mutator
    }
}

impl unique_ptr_WeightedSelector_Generator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_WeightedSelector_Generator {
        this as *mut default_delete_WeightedSelector_Generator
    }
}

impl unique_ptr_WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_WeightedSelector_Mutator {
        this as *mut default_delete_WeightedSelector_Mutator
    }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Worker { this as *mut default_delete_Worker }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Tree { this as *mut default_delete_Tree }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_d7b8 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_5682 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_76f7 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_d647 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_b018 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_4c6e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_05f0 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_2710 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_c2d7 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_50ad { &raw mut (*this).__deleter_ }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_9eae { &raw mut (*this).__deleter_ }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_1962 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_60b2 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_d0ff { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_aefc { &raw mut (*this).__deleter_ }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __temporary_buffer_deleter_pair_Slot_Statement_ptr {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __temporary_buffer_deleter_u32 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_CallMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CallMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CallMutator>();
        t
    }
}

impl unique_ptr_CombineMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CombineMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CombineMutator>();
        t
    }
}

impl unique_ptr_DataflowReducer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DataflowReducer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DataflowReducer>();
        t
    }
}

impl unique_ptr_DuplicateMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DuplicateMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DuplicateMutator>();
        t
    }
}

impl unique_ptr_ExpressionMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExpressionMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExpressionMutator>();
        t
    }
}

impl unique_ptr_ExpressionSimplifier {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExpressionSimplifier {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExpressionSimplifier>();
        t
    }
}

impl unique_ptr_FlagsStrategy {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FlagsStrategy {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FlagsStrategy>();
        t
    }
}

impl unique_ptr_FnGenerator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FnGenerator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FnGenerator>();
        t
    }
}

impl unique_ptr_InputMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut InputMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<InputMutator>();
        t
    }
}

impl unique_ptr_InsertMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut InsertMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<InsertMutator>();
        t
    }
}

impl unique_ptr_ListTrimmer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ListTrimmer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ListTrimmer>();
        t
    }
}

impl unique_ptr_NoneStrategy {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut NoneStrategy {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<NoneStrategy>();
        t
    }
}

impl unique_ptr_OperationMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut OperationMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<OperationMutator>();
        t
    }
}

impl unique_ptr_ProductiveSeeds {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ProductiveSeeds {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ProductiveSeeds>();
        t
    }
}

impl unique_ptr_RarityPartners {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RarityPartners {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RarityPartners>();
        t
    }
}

impl unique_ptr_RaritySeeds {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RaritySeeds {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RaritySeeds>();
        t
    }
}

impl unique_ptr_RecencySeeds {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RecencySeeds {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RecencySeeds>();
        t
    }
}

impl unique_ptr_RemoveMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RemoveMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RemoveMutator>();
        t
    }
}

impl unique_ptr_ReorderMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ReorderMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ReorderMutator>();
        t
    }
}

impl unique_ptr_SpliceMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SpliceMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SpliceMutator>();
        t
    }
}

impl unique_ptr_StatementRemover {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StatementRemover {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StatementRemover>();
        t
    }
}

impl unique_ptr_TournamentSeeds {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TournamentSeeds {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TournamentSeeds>();
        t
    }
}

impl unique_ptr_Truncator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Truncator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Truncator>();
        t
    }
}

impl unique_ptr_UniformPartners {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut UniformPartners {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<UniformPartners>();
        t
    }
}

impl unique_ptr_UniformSeeds {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut UniformSeeds {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<UniformSeeds>();
        t
    }
}

impl unique_ptr_Unwrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Unwrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Unwrapper>();
        t
    }
}

impl unique_ptr_WrapMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut WrapMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<WrapMutator>();
        t
    }
}

impl unique_ptr_AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AdaptiveSelector_Generator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AdaptiveSelector_Generator>();
        t
    }
}

impl unique_ptr_AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AdaptiveSelector_Mutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AdaptiveSelector_Mutator>();
        t
    }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AmplifyStrategy {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AmplifyStrategy>();
        t
    }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Corpus {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Corpus>();
        t
    }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CoverageMap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CoverageMap>();
        t
    }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DataChannel {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DataChannel>();
        t
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Environment {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Environment>();
        t
    }
}

impl unique_ptr_ExploreMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExploreMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExploreMutator>();
        t
    }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FeatureWeights {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FeatureWeights>();
        t
    }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Generator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Generator>();
        t
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GeneratorSet {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GeneratorSet>();
        t
    }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Minimizer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Minimizer>();
        t
    }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Mutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Mutator>();
        t
    }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MutatorSet {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MutatorSet>();
        t
    }
}

impl unique_ptr_ProbingMutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ProbingMutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ProbingMutator>();
        t
    }
}

impl unique_ptr_Program {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Program {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Program>();
        t
    }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Reducer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Reducer>();
        t
    }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ReprlChild {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ReprlChild>();
        t
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ScriptRunner {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ScriptRunner>();
        t
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Selector_const_Program {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Selector_const_Program>();
        t
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Selector_Generator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Selector_Generator>();
        t
    }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Selector_Mutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Selector_Mutator>();
        t
    }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SyntaxChecker {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SyntaxChecker>();
        t
    }
}

impl unique_ptr_WeightedSelector_Generator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut WeightedSelector_Generator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<WeightedSelector_Generator>();
        t
    }
}

impl unique_ptr_WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut WeightedSelector_Mutator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<WeightedSelector_Mutator>();
        t
    }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Worker {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Worker>();
        t
    }
}

impl unique_ptr_Binding_ptr_6dc5 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Binding {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Binding>();
        t
    }
}

impl unique_ptr_Scope_ptr_4bc0 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Scope {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Scope>();
        t
    }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ScopeAnalysis {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ScopeAnalysis>();
        t
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Tree {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Tree>();
        t
    }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_const_Identifier_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_Statement_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_Statement_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_2135 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_2135>();
        t
    }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_bf56 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_bf56>();
        t
    }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_425e {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_425e>();
        t
    }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_b13c {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_b13c>();
        t
    }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_5706 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_5706>();
        t
    }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_3dba {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_3dba>();
        t
    }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_a8e6 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_a8e6>();
        t
    }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_39d4 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_39d4>();
        t
    }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_baff {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_baff>();
        t
    }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_2050 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_2050>();
        t
    }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_f73e {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_f73e>();
        t
    }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_87f1 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_87f1>();
        t
    }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_2f8d {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_2f8d>();
        t
    }
}

impl unique_ptr_1363 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut pair_Slot_Statement_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<pair_Slot_Statement_ptr>();
        t
    }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut pair_Slot_Statement_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<pair_Slot_Statement_ptr>();
        t
    }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn __Cr_release_958f5(this: *mut Self) -> *mut string {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<string>();
        t
    }
}

impl unique_ptr_1a9b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut tuple_b298 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<tuple_b298>();
        t
    }
}

impl unique_ptr_ebfa {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut tuple_96ed {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<tuple_96ed>();
        t
    }
}

impl unique_ptr_c74d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut vector_ArgSpec {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<vector_ArgSpec>();
        t
    }
}

impl unique_ptr_u32___destruct_n_ref {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut u32 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<u32>();
        t
    }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut u32 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<u32>();
        t
    }
}

impl unique_ptr_CallMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CallMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CallMutator)).call(tmp);
        }
    }
}

impl unique_ptr_CombineMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CombineMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CombineMutator)).call(tmp);
        }
    }
}

impl unique_ptr_DataflowReducer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DataflowReducer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DataflowReducer)).call(tmp);
        }
    }
}

impl unique_ptr_DuplicateMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DuplicateMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DuplicateMutator)).call(tmp);
        }
    }
}

impl unique_ptr_ExpressionMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExpressionMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExpressionMutator)).call(tmp);
        }
    }
}

impl unique_ptr_ExpressionSimplifier {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExpressionSimplifier) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExpressionSimplifier)).call(tmp);
        }
    }
}

impl unique_ptr_FlagsStrategy {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FlagsStrategy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FlagsStrategy)).call(tmp);
        }
    }
}

impl unique_ptr_FnGenerator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FnGenerator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FnGenerator)).call(tmp);
        }
    }
}

impl unique_ptr_InputMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InputMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InputMutator)).call(tmp);
        }
    }
}

impl unique_ptr_InsertMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InsertMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InsertMutator)).call(tmp);
        }
    }
}

impl unique_ptr_ListTrimmer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ListTrimmer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ListTrimmer)).call(tmp);
        }
    }
}

impl unique_ptr_NoneStrategy {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut NoneStrategy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_NoneStrategy)).call(tmp);
        }
    }
}

impl unique_ptr_OperationMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut OperationMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_OperationMutator)).call(tmp);
        }
    }
}

impl unique_ptr_ProductiveSeeds {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ProductiveSeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ProductiveSeeds)).call(tmp);
        }
    }
}

impl unique_ptr_RarityPartners {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RarityPartners) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RarityPartners)).call(tmp);
        }
    }
}

impl unique_ptr_RaritySeeds {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RaritySeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RaritySeeds)).call(tmp);
        }
    }
}

impl unique_ptr_RecencySeeds {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RecencySeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RecencySeeds)).call(tmp);
        }
    }
}

impl unique_ptr_RemoveMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RemoveMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RemoveMutator)).call(tmp);
        }
    }
}

impl unique_ptr_ReorderMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ReorderMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ReorderMutator)).call(tmp);
        }
    }
}

impl unique_ptr_SpliceMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SpliceMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SpliceMutator)).call(tmp);
        }
    }
}

impl unique_ptr_StatementRemover {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StatementRemover) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StatementRemover)).call(tmp);
        }
    }
}

impl unique_ptr_TournamentSeeds {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TournamentSeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TournamentSeeds)).call(tmp);
        }
    }
}

impl unique_ptr_Truncator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Truncator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Truncator)).call(tmp);
        }
    }
}

impl unique_ptr_UniformPartners {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut UniformPartners) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_UniformPartners)).call(tmp);
        }
    }
}

impl unique_ptr_UniformSeeds {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut UniformSeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_UniformSeeds)).call(tmp);
        }
    }
}

impl unique_ptr_Unwrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Unwrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Unwrapper)).call(tmp);
        }
    }
}

impl unique_ptr_WrapMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WrapMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WrapMutator)).call(tmp);
        }
    }
}

impl unique_ptr_AdaptiveSelector_Generator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AdaptiveSelector_Generator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AdaptiveSelector_Generator)).call(tmp);
        }
    }
}

impl unique_ptr_AdaptiveSelector_Mutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AdaptiveSelector_Mutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AdaptiveSelector_Mutator)).call(tmp);
        }
    }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AmplifyStrategy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AmplifyStrategy)).call(tmp);
        }
    }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Corpus) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Corpus)).call(tmp);
        }
    }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CoverageMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CoverageMap)).call(tmp);
        }
    }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DataChannel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DataChannel)).call(tmp);
        }
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Environment) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Environment)).call(tmp);
        }
    }
}

impl unique_ptr_ExploreMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExploreMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExploreMutator)).call(tmp);
        }
    }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FeatureWeights) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FeatureWeights)).call(tmp);
        }
    }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Generator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Generator)).call(tmp);
        }
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GeneratorSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GeneratorSet)).call(tmp);
        }
    }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Minimizer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Minimizer)).call(tmp);
        }
    }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Mutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Mutator)).call(tmp);
        }
    }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MutatorSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_MutatorSet)).call(tmp);
        }
    }
}

impl unique_ptr_ProbingMutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ProbingMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ProbingMutator)).call(tmp);
        }
    }
}

impl unique_ptr_Program {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Program) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Program)).call(tmp);
        }
    }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Reducer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Reducer)).call(tmp);
        }
    }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ReprlChild) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ReprlChild)).call(tmp);
        }
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ScriptRunner) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ScriptRunner)).call(tmp);
        }
    }
}

impl unique_ptr_Selector_const_Program {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Selector_const_Program) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Selector_const_Program)).call(tmp);
        }
    }
}

impl unique_ptr_Selector_Generator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Selector_Generator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Selector_Generator)).call(tmp);
        }
    }
}

impl unique_ptr_Selector_Mutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Selector_Mutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Selector_Mutator)).call(tmp);
        }
    }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SyntaxChecker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SyntaxChecker)).call(tmp);
        }
    }
}

impl unique_ptr_Impl {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SyntaxChecker_Impl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Impl)).call(tmp);
        }
    }
}

impl unique_ptr_WeightedSelector_Generator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WeightedSelector_Generator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WeightedSelector_Generator)).call(tmp);
        }
    }
}

impl unique_ptr_WeightedSelector_Mutator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WeightedSelector_Mutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WeightedSelector_Mutator)).call(tmp);
        }
    }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Worker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Worker)).call(tmp);
        }
    }
}

impl unique_ptr_Binding_ptr_6dc5 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Binding) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __allocator_destructor_allocator_Binding::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_Scope_ptr_4bc0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Scope) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __allocator_destructor_allocator_Scope::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ScopeAnalysis) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ScopeAnalysis)).call(tmp);
        }
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Tree) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Tree)).call(tmp);
        }
    }
}

impl unique_ptr_63d1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_const_Identifier_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_d7b8::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9e5e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_Statement_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_5682::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_2135) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_76f7::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_bf56) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_d647::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a91a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_425e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_b018::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_dc03 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_b13c) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_4c6e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_523b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_5706) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_05f0::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6a19 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_3dba) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_2710::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_75e2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_a8e6) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_c2d7::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f24d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_39d4) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_50ad::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_baff) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_9eae::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_2050) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_1962::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_4fde {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_f73e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_60b2::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_87f1) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_d0ff::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a730 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_2f8d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_aefc::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1363 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut pair_Slot_Statement_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {}
    }
}

impl unique_ptr_84a4 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut pair_Slot_Statement_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __temporary_buffer_deleter_pair_Slot_Statement_ptr::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1a9b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut tuple_b298) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_5f6b)).call(tmp);
        }
    }
}

impl unique_ptr_ebfa {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut tuple_96ed) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_7cb9)).call(tmp);
        }
    }
}

impl unique_ptr_c74d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut vector_ArgSpec) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __allocator_destructor_allocator_vector_ArgSpec::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_u32___destruct_n_ref {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut u32) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {}
    }
}

impl unique_ptr_u32_181a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut u32) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __temporary_buffer_deleter_u32::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_585b(self, p1: *mut *mut __hash_node_base_022f, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_b878(self, p1: *mut *mut __hash_node_base_04d4, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_d300(self, p1: *mut *mut __hash_node_base_7f0f, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_0af0(self, p1: *mut *mut __hash_node_base_95dd, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_5601(self, p1: *mut *mut __hash_node_base_8948, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_aada(self, p1: *mut *mut __hash_node_base_da79, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_3062(self, p1: *mut *mut __hash_node_base_b30a, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_654d(self, p1: *mut atomic_usize, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4b8f {
    pub __ptr_: *mut *mut __hash_node_base_022f,
    pub __deleter_: __bucket_list_deallocator_bb7c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_692f {
    pub __ptr_: *mut *mut __hash_node_base_04d4,
    pub __deleter_: __bucket_list_deallocator_e9db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_d00c {
    pub __ptr_: *mut *mut __hash_node_base_7f0f,
    pub __deleter_: __bucket_list_deallocator_2f14,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_bb82 {
    pub __ptr_: *mut *mut __hash_node_base_95dd,
    pub __deleter_: __bucket_list_deallocator_3537,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9abb {
    pub __ptr_: *mut *mut __hash_node_base_8948,
    pub __deleter_: __bucket_list_deallocator_b972,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cc21 {
    pub __ptr_: *mut *mut __hash_node_base_da79,
    pub __deleter_: __bucket_list_deallocator_287b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1ee2 {
    pub __ptr_: *mut *mut __hash_node_base_b30a,
    pub __deleter_: __bucket_list_deallocator_3443,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_atomic_usize_array {
    pub __ptr_: *mut atomic_usize,
}

impl rt::Destroy for unique_ptr_atomic_usize_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_atomic_usize_array) { unique_ptr_atomic_usize_array::dtor(this) }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn new_8aa3() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_022f>(),
            __deleter_: __bucket_list_deallocator_bb7c::new(),
        }
    }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn new_20b9() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_04d4>(),
            __deleter_: __bucket_list_deallocator_e9db::new(),
        }
    }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn new_2706() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_7f0f>(),
            __deleter_: __bucket_list_deallocator_2f14::new(),
        }
    }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn new_b817() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_95dd>(),
            __deleter_: __bucket_list_deallocator_3537::new(),
        }
    }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn new_fa83() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_8948>(),
            __deleter_: __bucket_list_deallocator_b972::new(),
        }
    }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn new_3703() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_da79>(),
            __deleter_: __bucket_list_deallocator_287b::new(),
        }
    }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn new_3620() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_b30a>(),
            __deleter_: __bucket_list_deallocator_3443::new(),
        }
    }
}

impl unique_ptr_atomic_usize_array {
    #[inline]
    pub unsafe fn new_b4c1() -> Self { Self { __ptr_: std::ptr::null_mut::<atomic_usize>() } }

    // Private constructor used by make_unique & friends to pass the size that was allocated
    #[inline]
    pub unsafe fn new_9a56(p1: __private_constructor_tag, __ptr: *mut atomic_usize, __size: usize) -> Self {
        let this = Self { __ptr_: __ptr };
        _ = __unique_ptr_array_bounds_stateless::new(__size);
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_atomic_usize_ptr_0(this, Self::release(__u));
        this
    }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_atomic_usize_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_022f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_585b(__to_address_3489((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_04d4 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_b878(__to_address_29e8((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_7f0f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_d300(__to_address_f51d((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_95dd {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_0af0(__to_address_329c((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_8948 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_5601(__to_address_0ffb((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_da79 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_aada(__to_address_a510((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_b30a {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_3062(__to_address_7a63((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_atomic_usize_array {
    #[inline]
    pub unsafe fn op_index(mut self, __i: usize) -> *mut atomic_usize {
        rt::check!((*(&raw mut self as *const __unique_ptr_array_bounds_stateless)).__in_bounds_654d(__to_address_atomic_usize(self.__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        self.__ptr_.add(__i)
    }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_bb7c { &raw mut (*this).__deleter_ }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_e9db { &raw mut (*this).__deleter_ }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_2f14 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_3537 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_b972 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_287b { &raw mut (*this).__deleter_ }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_3443 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_bb7c {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_e9db {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_2f14 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_3537 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_b972 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_287b {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_3443 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_atomic_usize_array {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut atomic_usize {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<atomic_usize>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn reset_44d1(this: *mut Self, __ptr: *mut *mut __hash_node_base_022f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_bb7c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn reset_2d82(this: *mut Self, __ptr: *mut *mut __hash_node_base_04d4) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_e9db::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn reset_c6ba(this: *mut Self, __ptr: *mut *mut __hash_node_base_7f0f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_2f14::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn reset_d1c0(this: *mut Self, __ptr: *mut *mut __hash_node_base_95dd) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_3537::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn reset_5b76(this: *mut Self, __ptr: *mut *mut __hash_node_base_8948) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_b972::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn reset_1b68(this: *mut Self, __ptr: *mut *mut __hash_node_base_da79) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_287b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn reset_141c(this: *mut Self, __ptr: *mut *mut __hash_node_base_b30a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_3443::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_atomic_usize_array {
    #[inline]
    pub unsafe fn reset_atomic_usize_ptr_0(this: *mut Self, __ptr: *mut atomic_usize) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            (*(this as *const default_delete_atomic_usize_array)).call_atomic_usize_0(tmp);
        }
    }
}

impl unique_ptr_4b8f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_022f>();
        if !tmp.is_null() {
            __bucket_list_deallocator_bb7c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_692f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_04d4>();
        if !tmp.is_null() {
            __bucket_list_deallocator_e9db::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_d00c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_7f0f>();
        if !tmp.is_null() {
            __bucket_list_deallocator_2f14::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_bb82 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_95dd>();
        if !tmp.is_null() {
            __bucket_list_deallocator_3537::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9abb {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_8948>();
        if !tmp.is_null() {
            __bucket_list_deallocator_b972::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cc21 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_da79>();
        if !tmp.is_null() {
            __bucket_list_deallocator_287b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1ee2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_b30a>();
        if !tmp.is_null() {
            __bucket_list_deallocator_3443::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_atomic_usize_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<atomic_usize>();
        if !tmp.is_null() {
            (*(this as *const default_delete_atomic_usize_array)).call_atomic_usize_0(tmp);
        }
    }
}

#[inline]
pub unsafe fn op_eq_AmplifyStrategy_0c43(__x: unique_ptr_AmplifyStrategy, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_CoverageMap_ecab(__x: unique_ptr_CoverageMap, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Environment_932b(__x: unique_ptr_Environment, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_FeatureWeights_c54c(__x: unique_ptr_FeatureWeights, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_ScriptRunner_0dd2(__x: unique_ptr_ScriptRunner, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_e648(__x: unique_ptr_Selector_const_Program, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_ceca(__x: unique_ptr_Selector_Generator, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Selector_Mutator_7c4b(__x: unique_ptr_Selector_Mutator, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_ScopeAnalysis_0933(__x: unique_ptr_ScopeAnalysis, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Tree_default_delete_Tree(__x: unique_ptr_Tree, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_CallMutator_0() -> unique_ptr_CallMutator {
    let p_1 = rt::operator_new(size_of::<CallMutator>()) as *mut CallMutator;
    CallMutator::ctor(p_1);
    unique_ptr_CallMutator::new_default_delete_CallMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_CombineMutator_0() -> unique_ptr_CombineMutator {
    let p_1 = rt::operator_new(size_of::<CombineMutator>()) as *mut CombineMutator;
    CombineMutator::ctor(p_1);
    unique_ptr_CombineMutator::new_default_delete_CombineMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_DataflowReducer_0() -> unique_ptr_DataflowReducer {
    let p_1 = rt::operator_new(size_of::<DataflowReducer>()) as *mut DataflowReducer;
    DataflowReducer::ctor(p_1);
    unique_ptr_DataflowReducer::new_default_delete_DataflowReducer_0(p_1)
}

#[inline]
pub unsafe fn make_unique_DuplicateMutator_0() -> unique_ptr_DuplicateMutator {
    let p_1 = rt::operator_new(size_of::<DuplicateMutator>()) as *mut DuplicateMutator;
    DuplicateMutator::ctor(p_1);
    unique_ptr_DuplicateMutator::new_5170(p_1)
}

#[inline]
pub unsafe fn make_unique_ExpressionMutator_0() -> unique_ptr_ExpressionMutator {
    let p_1 = rt::operator_new(size_of::<ExpressionMutator>()) as *mut ExpressionMutator;
    ExpressionMutator::ctor(p_1);
    unique_ptr_ExpressionMutator::new_81c8(p_1)
}

#[inline]
pub unsafe fn make_unique_ExpressionSimplifier_0() -> unique_ptr_ExpressionSimplifier {
    let p_1 = rt::operator_new(size_of::<ExpressionSimplifier>()) as *mut ExpressionSimplifier;
    ExpressionSimplifier::ctor(p_1);
    unique_ptr_ExpressionSimplifier::new_2a13(p_1)
}

#[inline]
pub unsafe fn make_unique_FlagsStrategy_Settings_0(__args: *mut FlagsStrategy_Settings) -> unique_ptr_FlagsStrategy {
    unique_ptr_FlagsStrategy::new_default_delete_FlagsStrategy_0(rt::new_at(
        rt::operator_new(size_of::<FlagsStrategy>()) as *mut FlagsStrategy,
        FlagsStrategy::new(&mut rt::scoped(FlagsStrategy_Settings::new(__args)).0),
    ))
}

#[inline]
pub unsafe fn make_unique_FnGenerator_36db(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut f64,
    __args_4: *mut u32,
    __args_5: *mut Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector_Statement_ptr) -> bool>,
) -> unique_ptr_FnGenerator {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<FnGenerator>()) as *mut FnGenerator;
    string::ctor_0(t_2.p(), __args, rt::zeroed!(allocator_i8));
    FnGenerator::ctor(p_1, t_2.live(), string_view::__Cr_new_i8_ptr_1bb49(*__args_2), *__args_3, *__args_4, *__args_5);
    unique_ptr_FnGenerator::new_default_delete_FnGenerator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_InputMutator_0() -> unique_ptr_InputMutator {
    let p_1 = rt::operator_new(size_of::<InputMutator>()) as *mut InputMutator;
    InputMutator::ctor(p_1);
    unique_ptr_InputMutator::new_default_delete_InputMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_InsertMutator_06ce(
    __args: *const [i8; 10],
    __args_2: *const [i8; 62],
    __args_3: *mut i32,
    __args_4: *mut vector_string,
    __args_5: *mut bool,
) -> unique_ptr_InsertMutator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_string);
    let p_1 = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    InsertMutator::ctor(
        p_1,
        t_2.live(),
        string_view::__Cr_new_i8_ptr_1bb49(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_3.p() = vector_string::__Cr_new_vector_string_ref_d24a5(__args_4);
            t_3.live()
        },
        *__args_5,
        1,
        2,
        false,
        1,
        false,
    );
    unique_ptr_InsertMutator::new_default_delete_InsertMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_InsertMutator_514c(
    __args: *const [i8; 7],
    __args_2: *const [i8; 65],
    __args_3: *mut i32,
    __args_4: *mut vector_string,
    __args_5: *mut bool,
    __args_6: *mut i32,
    __args_7: *mut i32,
    __args_8: *mut bool,
    __args_9: *mut i32,
    __args_10: *mut bool,
) -> unique_ptr_InsertMutator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_string);
    let p_1 = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    InsertMutator::ctor(
        p_1,
        t_2.live(),
        string_view::__Cr_new_i8_ptr_1bb49(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_3.p() = vector_string::__Cr_new_vector_string_ref_d24a5(__args_4);
            t_3.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr_InsertMutator::new_default_delete_InsertMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_InsertMutator_3872(
    __args: *const [i8; 8],
    __args_2: *const [i8; 37],
    __args_3: *mut i32,
    __args_4: *mut vector_string,
    __args_5: *mut bool,
    __args_6: *mut i32,
    __args_7: *mut i32,
    __args_8: *mut bool,
    __args_9: *mut i32,
) -> unique_ptr_InsertMutator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_string);
    let p_1 = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    InsertMutator::ctor(
        p_1,
        t_2.live(),
        string_view::__Cr_new_i8_ptr_1bb49(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_3.p() = vector_string::__Cr_new_vector_string_ref_d24a5(__args_4);
            t_3.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        false,
    );
    unique_ptr_InsertMutator::new_default_delete_InsertMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_ListTrimmer_0() -> unique_ptr_ListTrimmer {
    let p_1 = rt::operator_new(size_of::<ListTrimmer>()) as *mut ListTrimmer;
    ListTrimmer::ctor(p_1);
    unique_ptr_ListTrimmer::new_default_delete_ListTrimmer_0(p_1)
}

#[inline]
pub unsafe fn make_unique_NoneStrategy_0() -> unique_ptr_NoneStrategy {
    unique_ptr_NoneStrategy::new_default_delete_NoneStrategy_0(rt::new_at(
        rt::operator_new(size_of::<NoneStrategy>()) as *mut NoneStrategy,
        NoneStrategy::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_OperationMutator_0() -> unique_ptr_OperationMutator {
    let p_1 = rt::operator_new(size_of::<OperationMutator>()) as *mut OperationMutator;
    OperationMutator::ctor(p_1);
    unique_ptr_OperationMutator::new_a762(p_1)
}

#[inline]
pub unsafe fn make_unique_ProductiveSeeds_JsonValue_ref_0(__args: *const JsonValue) -> unique_ptr_ProductiveSeeds {
    unique_ptr_ProductiveSeeds::new_default_delete_ProductiveSeeds_0(rt::new_at(
        rt::operator_new(size_of::<ProductiveSeeds>()) as *mut ProductiveSeeds,
        ProductiveSeeds::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_RarityPartners_Params_ref_0(__args: *mut RarityState_Params) -> unique_ptr_RarityPartners {
    unique_ptr_RarityPartners::new_default_delete_RarityPartners_0(rt::new_at(
        rt::operator_new(size_of::<RarityPartners>()) as *mut RarityPartners,
        RarityPartners::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_RaritySeeds_Params_ref_0(__args: *mut RarityState_Params) -> unique_ptr_RaritySeeds {
    unique_ptr_RaritySeeds::new_default_delete_RaritySeeds_0(rt::new_at(
        rt::operator_new(size_of::<RaritySeeds>()) as *mut RaritySeeds,
        RaritySeeds::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_RecencySeeds_JsonValue_ref_0(__args: *const JsonValue) -> unique_ptr_RecencySeeds {
    unique_ptr_RecencySeeds::new_default_delete_RecencySeeds_0(rt::new_at(
        rt::operator_new(size_of::<RecencySeeds>()) as *mut RecencySeeds,
        RecencySeeds::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_RemoveMutator_0() -> unique_ptr_RemoveMutator {
    let p_1 = rt::operator_new(size_of::<RemoveMutator>()) as *mut RemoveMutator;
    RemoveMutator::ctor(p_1);
    unique_ptr_RemoveMutator::new_default_delete_RemoveMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_ReorderMutator_0() -> unique_ptr_ReorderMutator {
    let p_1 = rt::operator_new(size_of::<ReorderMutator>()) as *mut ReorderMutator;
    ReorderMutator::ctor(p_1);
    unique_ptr_ReorderMutator::new_default_delete_ReorderMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_SpliceMutator_0() -> unique_ptr_SpliceMutator {
    let p_1 = rt::operator_new(size_of::<SpliceMutator>()) as *mut SpliceMutator;
    SpliceMutator::ctor(p_1);
    unique_ptr_SpliceMutator::new_default_delete_SpliceMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StatementRemover_0() -> unique_ptr_StatementRemover {
    let p_1 = rt::operator_new(size_of::<StatementRemover>()) as *mut StatementRemover;
    StatementRemover::ctor(p_1);
    unique_ptr_StatementRemover::new_9c09(p_1)
}

#[inline]
pub unsafe fn make_unique_TournamentSeeds_JsonValue_ref_0(__args: *const JsonValue) -> unique_ptr_TournamentSeeds {
    unique_ptr_TournamentSeeds::new_default_delete_TournamentSeeds_0(rt::new_at(
        rt::operator_new(size_of::<TournamentSeeds>()) as *mut TournamentSeeds,
        TournamentSeeds::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_Truncator_0() -> unique_ptr_Truncator {
    let p_1 = rt::operator_new(size_of::<Truncator>()) as *mut Truncator;
    Truncator::ctor(p_1);
    unique_ptr_Truncator::new_default_delete_Truncator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_UniformPartners_JsonValue_ref_0(__args: *const JsonValue) -> unique_ptr_UniformPartners {
    unique_ptr_UniformPartners::new_default_delete_UniformPartners_0(rt::new_at(
        rt::operator_new(size_of::<UniformPartners>()) as *mut UniformPartners,
        UniformPartners::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_UniformSeeds_0() -> unique_ptr_UniformSeeds {
    unique_ptr_UniformSeeds::new_default_delete_UniformSeeds_0(rt::new_at(
        rt::operator_new(size_of::<UniformSeeds>()) as *mut UniformSeeds,
        UniformSeeds::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_Unwrapper_0() -> unique_ptr_Unwrapper {
    let p_1 = rt::operator_new(size_of::<Unwrapper>()) as *mut Unwrapper;
    Unwrapper::ctor(p_1);
    unique_ptr_Unwrapper::new_default_delete_Unwrapper_0(p_1)
}

#[inline]
pub unsafe fn make_unique_WrapMutator_0() -> unique_ptr_WrapMutator {
    let p_1 = rt::operator_new(size_of::<WrapMutator>()) as *mut WrapMutator;
    WrapMutator::ctor(p_1);
    unique_ptr_WrapMutator::new_default_delete_WrapMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_c558(
    __args: *const [i8; 10],
    __args_2: *mut vector_pair_string_f64,
    __args_3: *mut AdaptiveSelector_Generator_Settings,
) -> unique_ptr_AdaptiveSelector_Generator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<AdaptiveSelector_Generator>()) as *mut AdaptiveSelector_Generator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    AdaptiveSelector_Generator::ctor(
        p_1,
        t_2.live(),
        {
            *t_3.p() = vector_pair_string_f64::new_vector_pair_string_f64_ref(__args_2);
            t_3.live()
        },
        __args_3,
    );
    unique_ptr_AdaptiveSelector_Generator::new_cd7c(p_1)
}

#[inline]
pub unsafe fn make_unique_46b6(
    __args: *const [i8; 8],
    __args_2: *mut vector_pair_string_f64,
    __args_3: *mut AdaptiveSelector_Mutator_Settings,
) -> unique_ptr_AdaptiveSelector_Mutator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<AdaptiveSelector_Mutator>()) as *mut AdaptiveSelector_Mutator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    AdaptiveSelector_Mutator::ctor(
        p_1,
        t_2.live(),
        {
            *t_3.p() = vector_pair_string_f64::new_vector_pair_string_f64_ref(__args_2);
            t_3.live()
        },
        __args_3,
    );
    unique_ptr_AdaptiveSelector_Mutator::new_bf53(p_1)
}

#[inline]
pub unsafe fn make_unique_Corpus_5a6b(
    __args: *mut unique_ptr_Selector_const_Program,
    __args_2: *mut unique_ptr_Selector_const_Program,
) -> unique_ptr_Corpus {
    let p_1 = rt::operator_new(size_of::<Corpus>()) as *mut Corpus;
    Corpus::ctor(p_1, unique_ptr_Selector_const_Program::new(__args), unique_ptr_Selector_const_Program::new(__args_2));
    unique_ptr_Corpus::new_default_delete_Corpus_0_Corpus_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ExploreMutator_0() -> unique_ptr_ExploreMutator {
    let p_1 = rt::operator_new(size_of::<ExploreMutator>()) as *mut ExploreMutator;
    ExploreMutator::ctor(p_1);
    unique_ptr_ExploreMutator::new_default_delete_ExploreMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_FeatureWeights_0() -> unique_ptr_FeatureWeights {
    let p_1 = rt::operator_new(size_of::<FeatureWeights>()) as *mut FeatureWeights;
    FeatureWeights::ctor(p_1);
    unique_ptr_FeatureWeights::new_default_delete_FeatureWeights_0_FeatureWeights_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_GeneratorSet_0() -> unique_ptr_GeneratorSet {
    unique_ptr_GeneratorSet::new_default_delete_GeneratorSet_0_GeneratorSet_ptr(rt::new_at(
        rt::operator_new(size_of::<GeneratorSet>()) as *mut GeneratorSet,
        GeneratorSet::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_Minimizer_MinimizerOptions_ref_0(__args: *mut MinimizerOptions) -> unique_ptr_Minimizer {
    let p_1 = rt::operator_new(size_of::<Minimizer>()) as *mut Minimizer;
    Minimizer::ctor(p_1, *__args);
    unique_ptr_Minimizer::new_default_delete_Minimizer_0_Minimizer_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_MutatorSet_0() -> unique_ptr_MutatorSet {
    unique_ptr_MutatorSet::new_default_delete_MutatorSet_0_MutatorSet_ptr(rt::new_at(
        rt::operator_new(size_of::<MutatorSet>()) as *mut MutatorSet,
        MutatorSet::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_ProbingMutator_0() -> unique_ptr_ProbingMutator {
    let p_1 = rt::operator_new(size_of::<ProbingMutator>()) as *mut ProbingMutator;
    ProbingMutator::ctor(p_1);
    unique_ptr_ProbingMutator::new_default_delete_ProbingMutator_0(p_1)
}

#[inline]
pub unsafe fn make_unique_SyntaxChecker_0() -> unique_ptr_SyntaxChecker {
    let p_1 = rt::operator_new(size_of::<SyntaxChecker>()) as *mut SyntaxChecker;
    SyntaxChecker::ctor(p_1);
    unique_ptr_SyntaxChecker::new_default_delete_SyntaxChecker_0_SyntaxChecker_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_Impl_0() -> unique_ptr_Impl {
    unique_ptr_Impl::new_default_delete_Impl_0(rt::new_at(
        rt::operator_new(size_of::<SyntaxChecker_Impl>()) as *mut SyntaxChecker_Impl,
        SyntaxChecker_Impl::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_7a94(
    __args: *const [i8; 10],
    __args_2: *mut vector_pair_string_f64,
) -> unique_ptr_WeightedSelector_Generator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<WeightedSelector_Generator>()) as *mut WeightedSelector_Generator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    WeightedSelector_Generator::ctor(p_1, t_2.live(), {
        *t_3.p() = vector_pair_string_f64::new_vector_pair_string_f64_ref(__args_2);
        t_3.live()
    });
    unique_ptr_WeightedSelector_Generator::new_1abe(p_1)
}

#[inline]
pub unsafe fn make_unique_e76b(
    __args: *const [i8; 8],
    __args_2: *mut vector_pair_string_f64,
) -> unique_ptr_WeightedSelector_Mutator {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<WeightedSelector_Mutator>()) as *mut WeightedSelector_Mutator;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    WeightedSelector_Mutator::ctor(p_1, t_2.live(), {
        *t_3.p() = vector_pair_string_f64::new_vector_pair_string_f64_ref(__args_2);
        t_3.live()
    });
    unique_ptr_WeightedSelector_Mutator::new_80b9(p_1)
}

#[inline]
pub unsafe fn make_unique_Worker_Fuzzer_ptr_i32_ref_0(__args: *mut Fuzzer, __args_2: i32) -> unique_ptr_Worker {
    let p_1 = rt::operator_new(size_of::<Worker>()) as *mut Worker;
    Worker::ctor(p_1, __args, __args_2);
    unique_ptr_Worker::new_default_delete_Worker_0(p_1)
}

#[inline]
pub unsafe fn make_unique_ScopeAnalysis_0() -> unique_ptr_ScopeAnalysis {
    let p_1 = rt::operator_new(size_of::<ScopeAnalysis>()) as *mut ScopeAnalysis;
    ScopeAnalysis::ctor(p_1);
    unique_ptr_ScopeAnalysis::new_default_delete_ScopeAnalysis_0_ScopeAnalysis_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_Tree_0() -> unique_ptr_Tree {
    unique_ptr_Tree::new_default_delete_Tree_0_Tree_ptr(rt::new_at(
        rt::operator_new(size_of::<Tree>()) as *mut Tree,
        Tree::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_atomic_usize_array_0(__n: usize) -> unique_ptr_atomic_usize_array {
    let p_1 = rt::operator_new(rt::array_size::<atomic_usize>(__n, 0)) as *mut atomic_usize;
    rt::construct_array(p_1, __n, |e_2| *e_2 = atomic_usize::new());
    unique_ptr_atomic_usize_array::new_9a56(rt::zeroed!(__private_constructor_tag), p_1, __n)
}
