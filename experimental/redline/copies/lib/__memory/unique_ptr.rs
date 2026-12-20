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

use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, SyntaxChecker_Impl};
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, AdaptiveSelector_Settings};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::weighted_selector::WeightedSelector;
use crate::experimental::redline::corpus::corpus::{
    Corpus, ProductiveSeeds, ProductiveSeeds_vtable, RarityPartners, RarityPartners_vtable, RaritySeeds,
    RaritySeeds_vtable, RecencySeeds, RecencySeeds_vtable, TournamentSeeds, TournamentSeeds_vtable, UniformPartners,
    UniformPartners_vtable, UniformSeeds, UniformSeeds_vtable,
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
use crate::experimental::redline::fast::scope::ScopeAnalysis;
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
use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::__hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::__memory::allocator::{allocator, allocator_2146, allocator_5b20, allocator_e372, allocator_e982};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_6a19_f6a19, __Cr_unique_ptr_Impl_e19e3, __Cr_unique_ptr_a730_aa730,
    __Cr_unique_ptr_b539b, unique_ptr_1363, unique_ptr_1a9b, unique_ptr_4fde, unique_ptr_523b, unique_ptr_5867,
    unique_ptr_63d1, unique_ptr_67ba, unique_ptr_75e2, unique_ptr_84a4, unique_ptr_9338, unique_ptr_9e5e,
    unique_ptr_AdaptiveSelector_Generator, unique_ptr_AdaptiveSelector_Mutator, unique_ptr_AmplifyStrategy,
    unique_ptr_Binding_ptr_6dc5, unique_ptr_CallMutator, unique_ptr_CombineMutator, unique_ptr_Corpus,
    unique_ptr_CoverageMap, unique_ptr_DataChannel, unique_ptr_DataflowReducer, unique_ptr_DuplicateMutator,
    unique_ptr_Environment, unique_ptr_ExploreMutator, unique_ptr_ExpressionMutator, unique_ptr_ExpressionSimplifier,
    unique_ptr_FeatureWeights, unique_ptr_FlagsStrategy, unique_ptr_FnGenerator, unique_ptr_Generator,
    unique_ptr_GeneratorSet, unique_ptr_InputMutator, unique_ptr_InsertMutator, unique_ptr_ListTrimmer,
    unique_ptr_Minimizer, unique_ptr_Mutator, unique_ptr_MutatorSet, unique_ptr_NoneStrategy,
    unique_ptr_OperationMutator, unique_ptr_ProbingMutator, unique_ptr_ProductiveSeeds, unique_ptr_Program,
    unique_ptr_RarityPartners, unique_ptr_RaritySeeds, unique_ptr_RecencySeeds, unique_ptr_Reducer,
    unique_ptr_RemoveMutator, unique_ptr_ReorderMutator, unique_ptr_ReprlChild, unique_ptr_ScopeAnalysis,
    unique_ptr_Scope_ptr_4bc0, unique_ptr_ScriptRunner, unique_ptr_Selector_Generator, unique_ptr_Selector_Mutator,
    unique_ptr_Selector_const_Program, unique_ptr_SpliceMutator, unique_ptr_StatementRemover, unique_ptr_SyntaxChecker,
    unique_ptr_TournamentSeeds, unique_ptr_Tree, unique_ptr_Truncator, unique_ptr_UniformPartners,
    unique_ptr_UniformSeeds, unique_ptr_Unwrapper, unique_ptr_WeightedSelector_Generator,
    unique_ptr_WeightedSelector_Mutator, unique_ptr_Worker, unique_ptr_WrapMutator, unique_ptr_a91a,
    unique_ptr_atomic_usize_array, unique_ptr_b877, unique_ptr_c19f, unique_ptr_c74d, unique_ptr_dc03, unique_ptr_ebfa,
    unique_ptr_f24d, unique_ptr_u32_181a,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_87f1, __tree_node_destructor};
use crate::lib::__utility::pair::{
    pair_const_string_Action, pair_const_string_map_string_usize, pair_const_string_vector_Hit,
    pair_const_string_view_BindingInfo,
};
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::lib::__vector::vector::{__Cr_vector_Statement_ptr_35b77, vector_pair_string_f64, vector_string};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{
    __hash_value_type_string_Action, __hash_value_type_string_view_BindingInfo, __value_type_string_map_string_usize,
    __value_type_string_vector_Hit,
};

impl __Cr_default_delete_b7b17<CallMutator> {
    #[inline]
    pub unsafe fn call_CallMutator_ptr(self, __ptr: *mut CallMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CombineMutator> {
    #[inline]
    pub unsafe fn call_CombineMutator_ptr(self, __ptr: *mut CombineMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CombineMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DataflowReducer> {
    #[inline]
    pub unsafe fn call_DataflowReducer_ptr(self, __ptr: *mut DataflowReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DataflowReducer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DuplicateMutator> {
    #[inline]
    pub unsafe fn call_DuplicateMutator_ptr(self, __ptr: *mut DuplicateMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DuplicateMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExpressionMutator> {
    #[inline]
    pub unsafe fn call_ExpressionMutator_ptr(self, __ptr: *mut ExpressionMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExpressionSimplifier> {
    #[inline]
    pub unsafe fn call_ExpressionSimplifier_ptr(self, __ptr: *mut ExpressionSimplifier) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionSimplifier_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FlagsStrategy> {
    #[inline]
    pub unsafe fn call_FlagsStrategy_ptr(self, __ptr: *mut FlagsStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FlagsStrategy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FnGenerator> {
    #[inline]
    pub unsafe fn call_FnGenerator_ptr(self, __ptr: *mut FnGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FnGenerator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InputMutator> {
    #[inline]
    pub unsafe fn call_InputMutator_ptr(self, __ptr: *mut InputMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InputMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InsertMutator> {
    #[inline]
    pub unsafe fn call_InsertMutator_ptr(self, __ptr: *mut InsertMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InsertMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ListTrimmer> {
    #[inline]
    pub unsafe fn call_ListTrimmer_ptr(self, __ptr: *mut ListTrimmer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListTrimmer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NoneStrategy> {
    #[inline]
    pub unsafe fn call_NoneStrategy_ptr(self, __ptr: *mut NoneStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NoneStrategy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OperationMutator> {
    #[inline]
    pub unsafe fn call_OperationMutator_ptr(self, __ptr: *mut OperationMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OperationMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ProductiveSeeds> {
    #[inline]
    pub unsafe fn call_ProductiveSeeds_ptr(self, __ptr: *mut ProductiveSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProductiveSeeds_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RarityPartners> {
    #[inline]
    pub unsafe fn call_RarityPartners_ptr(self, __ptr: *mut RarityPartners) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RarityPartners_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RaritySeeds> {
    #[inline]
    pub unsafe fn call_RaritySeeds_ptr(self, __ptr: *mut RaritySeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RaritySeeds_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RecencySeeds> {
    #[inline]
    pub unsafe fn call_RecencySeeds_ptr(self, __ptr: *mut RecencySeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RecencySeeds_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RemoveMutator> {
    #[inline]
    pub unsafe fn call_RemoveMutator_ptr(self, __ptr: *mut RemoveMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RemoveMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ReorderMutator> {
    #[inline]
    pub unsafe fn call_ReorderMutator_ptr(self, __ptr: *mut ReorderMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReorderMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SpliceMutator> {
    #[inline]
    pub unsafe fn call_SpliceMutator_ptr(self, __ptr: *mut SpliceMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpliceMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StatementRemover> {
    #[inline]
    pub unsafe fn call_StatementRemover_ptr(self, __ptr: *mut StatementRemover) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatementRemover_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TournamentSeeds> {
    #[inline]
    pub unsafe fn call_TournamentSeeds_ptr(self, __ptr: *mut TournamentSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TournamentSeeds_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Truncator> {
    #[inline]
    pub unsafe fn call_Truncator_ptr(self, __ptr: *mut Truncator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Truncator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UniformPartners> {
    #[inline]
    pub unsafe fn call_UniformPartners_ptr(self, __ptr: *mut UniformPartners) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UniformPartners_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<UniformSeeds> {
    #[inline]
    pub unsafe fn call_UniformSeeds_ptr(self, __ptr: *mut UniformSeeds) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UniformSeeds_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Unwrapper> {
    #[inline]
    pub unsafe fn call_Unwrapper_ptr(self, __ptr: *mut Unwrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Unwrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WrapMutator> {
    #[inline]
    pub unsafe fn call_WrapMutator_ptr(self, __ptr: *mut WrapMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WrapMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AmplifyStrategy> {
    #[inline]
    pub unsafe fn call_AmplifyStrategy_ptr(self, __ptr: *mut AmplifyStrategy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AmplifyStrategy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Corpus> {
    #[inline]
    pub unsafe fn call_Corpus_ptr(self, __ptr: *mut Corpus) {
        if !__ptr.is_null() {
            Corpus::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CoverageMap> {
    #[inline]
    pub unsafe fn call_CoverageMap_ptr(self, __ptr: *mut CoverageMap) {
        if !__ptr.is_null() {
            CoverageMap::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DataChannel> {
    #[inline]
    pub unsafe fn call_DataChannel_ptr(self, __ptr: *mut DataChannel) {
        if !__ptr.is_null() {
            DataChannel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Environment> {
    #[inline]
    pub unsafe fn call_Environment_ptr(self, __ptr: *mut Environment) {
        if !__ptr.is_null() {
            Environment::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ExploreMutator> {
    #[inline]
    pub unsafe fn call_ExploreMutator_ptr(self, __ptr: *mut ExploreMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExploreMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FeatureWeights> {
    #[inline]
    pub unsafe fn call_FeatureWeights_ptr(self, __ptr: *mut FeatureWeights) {
        if !__ptr.is_null() {
            FeatureWeights::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Generator> {
    #[inline]
    pub unsafe fn call_Generator_ptr(self, __ptr: *mut Generator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Generator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GeneratorSet> {
    #[inline]
    pub unsafe fn call_GeneratorSet_ptr(self, __ptr: *mut GeneratorSet) {
        if !__ptr.is_null() {
            GeneratorSet::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Minimizer> {
    #[inline]
    pub unsafe fn call_Minimizer_ptr(self, __ptr: *mut Minimizer) {
        if !__ptr.is_null() {
            Minimizer::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Mutator> {
    #[inline]
    pub unsafe fn call_Mutator_ptr(self, __ptr: *mut Mutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Mutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<MutatorSet> {
    #[inline]
    pub unsafe fn call_MutatorSet_ptr(self, __ptr: *mut MutatorSet) {
        if !__ptr.is_null() {
            MutatorSet::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ProbingMutator> {
    #[inline]
    pub unsafe fn call_ProbingMutator_ptr(self, __ptr: *mut ProbingMutator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProbingMutator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Program> {
    #[inline]
    pub unsafe fn call_Program_ptr(self, __ptr: *mut Program) {
        if !__ptr.is_null() {
            Program::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Reducer> {
    #[inline]
    pub unsafe fn call_Reducer_ptr(self, __ptr: *mut Reducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Reducer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ReprlChild> {
    #[inline]
    pub unsafe fn call_ReprlChild_ptr(self, __ptr: *mut ReprlChild) {
        if !__ptr.is_null() {
            ReprlChild::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScriptRunner> {
    #[inline]
    pub unsafe fn call_ScriptRunner_ptr(self, __ptr: *mut ScriptRunner) {
        if !__ptr.is_null() {
            ScriptRunner::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SyntaxChecker_Impl> {
    #[inline]
    pub unsafe fn __Cr_call_Impl_ptr_const_7223d(self, __ptr: *mut SyntaxChecker_Impl) {
        if !__ptr.is_null() {
            SyntaxChecker_Impl::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SyntaxChecker> {
    #[inline]
    pub unsafe fn call_SyntaxChecker_ptr(self, __ptr: *mut SyntaxChecker) {
        if !__ptr.is_null() {
            SyntaxChecker::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Worker> {
    #[inline]
    pub unsafe fn call_Worker_ptr(self, __ptr: *mut Worker) {
        if !__ptr.is_null() {
            Worker::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ScopeAnalysis> {
    #[inline]
    pub unsafe fn call_ScopeAnalysis_ptr(self, __ptr: *mut ScopeAnalysis) {
        if !__ptr.is_null() {
            ScopeAnalysis::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Tree> {
    #[inline]
    pub unsafe fn call_Tree_ptr(self, __ptr: *mut Tree) {
        if !__ptr.is_null() {
            Tree::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for unique_ptr_CallMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallMutator) { unique_ptr_CallMutator::__Cr_dtor_5e45b(this) }
}

impl rt::Destroy for unique_ptr_CombineMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CombineMutator) { unique_ptr_CombineMutator::__Cr_dtor_2ebd6(this) }
}

impl rt::Destroy for unique_ptr_DataflowReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DataflowReducer) { unique_ptr_DataflowReducer::__Cr_dtor_7a51a(this) }
}

impl rt::Destroy for unique_ptr_DuplicateMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DuplicateMutator) { unique_ptr_DuplicateMutator::__Cr_dtor_b3ef7(this) }
}

impl rt::Destroy for unique_ptr_ExpressionMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExpressionMutator) { unique_ptr_ExpressionMutator::__Cr_dtor_2f771(this) }
}

impl rt::Destroy for unique_ptr_ExpressionSimplifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExpressionSimplifier) {
        unique_ptr_ExpressionSimplifier::__Cr_dtor_7191f(this)
    }
}

impl rt::Destroy for unique_ptr_FlagsStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FlagsStrategy) { unique_ptr_FlagsStrategy::__Cr_dtor_cf114(this) }
}

impl rt::Destroy for unique_ptr_FnGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FnGenerator) { unique_ptr_FnGenerator::__Cr_dtor_7572a(this) }
}

impl rt::Destroy for unique_ptr_InputMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InputMutator) { unique_ptr_InputMutator::__Cr_dtor_8ebd9(this) }
}

impl rt::Destroy for unique_ptr_InsertMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InsertMutator) { unique_ptr_InsertMutator::__Cr_dtor_78239(this) }
}

impl rt::Destroy for unique_ptr_ListTrimmer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ListTrimmer) { unique_ptr_ListTrimmer::__Cr_dtor_2977a(this) }
}

impl rt::Destroy for unique_ptr_NoneStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NoneStrategy) { unique_ptr_NoneStrategy::__Cr_dtor_36702(this) }
}

impl rt::Destroy for unique_ptr_OperationMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OperationMutator) { unique_ptr_OperationMutator::__Cr_dtor_694b9(this) }
}

impl rt::Destroy for unique_ptr_ProductiveSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProductiveSeeds) { unique_ptr_ProductiveSeeds::__Cr_dtor_1ebe8(this) }
}

impl rt::Destroy for unique_ptr_RarityPartners {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RarityPartners) { unique_ptr_RarityPartners::__Cr_dtor_7d362(this) }
}

impl rt::Destroy for unique_ptr_RaritySeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RaritySeeds) { unique_ptr_RaritySeeds::__Cr_dtor_b305f(this) }
}

impl rt::Destroy for unique_ptr_RecencySeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RecencySeeds) { unique_ptr_RecencySeeds::__Cr_dtor_72d82(this) }
}

impl rt::Destroy for unique_ptr_RemoveMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RemoveMutator) { unique_ptr_RemoveMutator::__Cr_dtor_6cbab(this) }
}

impl rt::Destroy for unique_ptr_ReorderMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReorderMutator) { unique_ptr_ReorderMutator::__Cr_dtor_f0555(this) }
}

impl rt::Destroy for unique_ptr_SpliceMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SpliceMutator) { unique_ptr_SpliceMutator::__Cr_dtor_a049e(this) }
}

impl rt::Destroy for unique_ptr_StatementRemover {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StatementRemover) { unique_ptr_StatementRemover::__Cr_dtor_d7dca(this) }
}

impl rt::Destroy for unique_ptr_TournamentSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TournamentSeeds) { unique_ptr_TournamentSeeds::__Cr_dtor_27227(this) }
}

impl rt::Destroy for unique_ptr_Truncator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Truncator) { unique_ptr_Truncator::__Cr_dtor_8a3da(this) }
}

impl rt::Destroy for unique_ptr_UniformPartners {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UniformPartners) { unique_ptr_UniformPartners::__Cr_dtor_db769(this) }
}

impl rt::Destroy for unique_ptr_UniformSeeds {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UniformSeeds) { unique_ptr_UniformSeeds::__Cr_dtor_8404d(this) }
}

impl rt::Destroy for unique_ptr_Unwrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Unwrapper) { unique_ptr_Unwrapper::__Cr_dtor_2877e(this) }
}

impl rt::Destroy for unique_ptr_WrapMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WrapMutator) { unique_ptr_WrapMutator::__Cr_dtor_3913a(this) }
}

impl rt::Destroy for unique_ptr_AdaptiveSelector_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AdaptiveSelector_Generator) {
        unique_ptr_AdaptiveSelector_Generator::__Cr_dtor_90bbd(this)
    }
}

impl rt::Destroy for unique_ptr_AdaptiveSelector_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AdaptiveSelector_Mutator) {
        unique_ptr_AdaptiveSelector_Mutator::__Cr_dtor_90bbd(this)
    }
}

impl rt::Destroy for unique_ptr_AmplifyStrategy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AmplifyStrategy) { unique_ptr_AmplifyStrategy::__Cr_dtor_ab323(this) }
}

impl rt::Destroy for unique_ptr_Corpus {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Corpus) { unique_ptr_Corpus::__Cr_dtor_d580d(this) }
}

impl rt::Destroy for unique_ptr_CoverageMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CoverageMap) { unique_ptr_CoverageMap::__Cr_dtor_28462(this) }
}

impl rt::Destroy for unique_ptr_DataChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DataChannel) { unique_ptr_DataChannel::__Cr_dtor_3663a(this) }
}

impl rt::Destroy for unique_ptr_Environment {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Environment) { unique_ptr_Environment::__Cr_dtor_b37dd(this) }
}

impl rt::Destroy for unique_ptr_ExploreMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExploreMutator) { unique_ptr_ExploreMutator::__Cr_dtor_41a0f(this) }
}

impl rt::Destroy for unique_ptr_FeatureWeights {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FeatureWeights) { unique_ptr_FeatureWeights::__Cr_dtor_662ab(this) }
}

impl rt::Destroy for unique_ptr_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Generator) { unique_ptr_Generator::__Cr_dtor_39876(this) }
}

impl rt::Destroy for unique_ptr_GeneratorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GeneratorSet) { unique_ptr_GeneratorSet::__Cr_dtor_eebc6(this) }
}

impl rt::Destroy for unique_ptr_Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Minimizer) { unique_ptr_Minimizer::__Cr_dtor_171b5(this) }
}

impl rt::Destroy for unique_ptr_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Mutator) { unique_ptr_Mutator::__Cr_dtor_e50bf(this) }
}

impl rt::Destroy for unique_ptr_MutatorSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MutatorSet) { unique_ptr_MutatorSet::__Cr_dtor_68074(this) }
}

impl rt::Destroy for unique_ptr_ProbingMutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ProbingMutator) { unique_ptr_ProbingMutator::__Cr_dtor_2f735(this) }
}

impl rt::Destroy for unique_ptr_Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Program) { unique_ptr_Program::__Cr_dtor_db345(this) }
}

impl rt::Destroy for unique_ptr_Reducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Reducer) { unique_ptr_Reducer::__Cr_dtor_2c657(this) }
}

impl rt::Destroy for unique_ptr_ReprlChild {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReprlChild) { unique_ptr_ReprlChild::__Cr_dtor_f390d(this) }
}

impl rt::Destroy for unique_ptr_ScriptRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScriptRunner) { unique_ptr_ScriptRunner::__Cr_dtor_372ab(this) }
}

impl rt::Destroy for unique_ptr_Selector_const_Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Selector_const_Program) {
        unique_ptr_Selector_const_Program::__Cr_dtor_29149::<*const Program>(this)
    }
}

impl rt::Destroy for unique_ptr_Selector_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Selector_Generator) {
        unique_ptr_Selector_Generator::__Cr_dtor_29149::<*mut Generator>(this)
    }
}

impl rt::Destroy for unique_ptr_Selector_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Selector_Mutator) {
        unique_ptr_Selector_Mutator::__Cr_dtor_29149::<*mut Mutator>(this)
    }
}

impl rt::Destroy for unique_ptr_SyntaxChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SyntaxChecker) { unique_ptr_SyntaxChecker::__Cr_dtor_805b8(this) }
}

impl rt::Destroy for unique_ptr_WeightedSelector_Generator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeightedSelector_Generator) {
        unique_ptr_WeightedSelector_Generator::__Cr_dtor_15267(this)
    }
}

impl rt::Destroy for unique_ptr_WeightedSelector_Mutator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WeightedSelector_Mutator) {
        unique_ptr_WeightedSelector_Mutator::__Cr_dtor_15267(this)
    }
}

impl rt::Destroy for unique_ptr_Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Worker) { unique_ptr_Worker::__Cr_dtor_3e2e4(this) }
}

impl rt::Destroy for unique_ptr_Binding_ptr_6dc5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Binding_ptr_6dc5) { unique_ptr_Binding_ptr_6dc5::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_Scope_ptr_4bc0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Scope_ptr_4bc0) { unique_ptr_Scope_ptr_4bc0::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for unique_ptr_ScopeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ScopeAnalysis) { unique_ptr_ScopeAnalysis::__Cr_dtor_e7687(this) }
}

impl rt::Destroy for unique_ptr_Tree {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Tree) { unique_ptr_Tree::__Cr_dtor_78677(this) }
}

impl rt::Destroy for unique_ptr_63d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_63d1) { unique_ptr_63d1::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_9e5e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9e5e) { unique_ptr_9e5e::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_5867 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5867) { unique_ptr_5867::__Cr_dtor_128e0(this) }
}

impl rt::Destroy for unique_ptr_9338 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9338) { unique_ptr_9338::__Cr_dtor_111f1(this) }
}

impl rt::Destroy for unique_ptr_a91a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a91a) { unique_ptr_a91a::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_dc03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dc03) { unique_ptr_dc03::__Cr_dtor_173cb(this) }
}

impl rt::Destroy for unique_ptr_523b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_523b) { unique_ptr_523b::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_6a19_f6a19 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_6a19_f6a19) { __Cr_unique_ptr_6a19_f6a19::__Cr_dtor_02735(this) }
}

impl rt::Destroy for unique_ptr_75e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_75e2) { unique_ptr_75e2::__Cr_dtor_02735(this) }
}

impl rt::Destroy for unique_ptr_f24d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f24d) { unique_ptr_f24d::__Cr_dtor_02735(this) }
}

impl rt::Destroy for unique_ptr_67ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_67ba) { unique_ptr_67ba::__Cr_dtor_39202(this) }
}

impl rt::Destroy for unique_ptr_c19f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c19f) { unique_ptr_c19f::__Cr_dtor_ac4c4(this) }
}

impl rt::Destroy for unique_ptr_4fde {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4fde) { unique_ptr_4fde::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_b877 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b877) { unique_ptr_b877::__Cr_dtor_97dc1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a730_aa730 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a730_aa730) { __Cr_unique_ptr_a730_aa730::__Cr_dtor_7c88f(this) }
}

impl rt::Destroy for unique_ptr_1363 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1363) { unique_ptr_1363::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_84a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_84a4) { unique_ptr_84a4::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_1a9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1a9b) { unique_ptr_1a9b::__Cr_dtor_6c109(this) }
}

impl rt::Destroy for unique_ptr_ebfa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ebfa) { unique_ptr_ebfa::__Cr_dtor_6c109(this) }
}

impl rt::Destroy for unique_ptr_c74d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c74d) { unique_ptr_c74d::__Cr_dtor_492bf(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<u32, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<u32, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<u32, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_u32_181a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_u32_181a) { unique_ptr_u32_181a::__Cr_dtor_e70fb(this) }
}

impl unique_ptr_AmplifyStrategy {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_AmplifyStrategy_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_AmplifyStrategy_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab323(this: *mut Self) {
        Self::reset_AmplifyStrategy_ptr(this, std::ptr::null_mut::<AmplifyStrategy>());
    }

    #[inline]
    pub unsafe fn reset_AmplifyStrategy_ptr(this: *mut Self, __p: *mut AmplifyStrategy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AmplifyStrategy> { _empty: 0, _of: std::marker::PhantomData }
                .call_AmplifyStrategy_ptr(tmp);
        }
    }
}

impl unique_ptr_Corpus {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Corpus_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Corpus_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d580d(this: *mut Self) { Self::reset_Corpus_ptr(this, std::ptr::null_mut::<Corpus>()); }

    #[inline]
    pub unsafe fn reset_Corpus_ptr(this: *mut Self, __p: *mut Corpus) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Corpus> { _empty: 0, _of: std::marker::PhantomData }.call_Corpus_ptr(tmp);
        }
    }
}

impl unique_ptr_CoverageMap {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CoverageMap_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CoverageMap_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_28462(this: *mut Self) {
        Self::reset_CoverageMap_ptr(this, std::ptr::null_mut::<CoverageMap>());
    }

    #[inline]
    pub unsafe fn reset_CoverageMap_ptr(this: *mut Self, __p: *mut CoverageMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CoverageMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_CoverageMap_ptr(tmp);
        }
    }
}

impl unique_ptr_DataChannel {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_DataChannel_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_DataChannel_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3663a(this: *mut Self) {
        Self::reset_DataChannel_ptr(this, std::ptr::null_mut::<DataChannel>());
    }

    #[inline]
    pub unsafe fn reset_DataChannel_ptr(this: *mut Self, __p: *mut DataChannel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DataChannel> { _empty: 0, _of: std::marker::PhantomData }
                .call_DataChannel_ptr(tmp);
        }
    }
}

impl unique_ptr_Environment {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Environment_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Environment_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b37dd(this: *mut Self) {
        Self::reset_Environment_ptr(this, std::ptr::null_mut::<Environment>());
    }

    #[inline]
    pub unsafe fn reset_Environment_ptr(this: *mut Self, __p: *mut Environment) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Environment> { _empty: 0, _of: std::marker::PhantomData }
                .call_Environment_ptr(tmp);
        }
    }
}

impl unique_ptr_FeatureWeights {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_FeatureWeights_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_FeatureWeights_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_662ab(this: *mut Self) {
        Self::reset_FeatureWeights_ptr(this, std::ptr::null_mut::<FeatureWeights>());
    }

    #[inline]
    pub unsafe fn reset_FeatureWeights_ptr(this: *mut Self, __p: *mut FeatureWeights) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FeatureWeights> { _empty: 0, _of: std::marker::PhantomData }
                .call_FeatureWeights_ptr(tmp);
        }
    }
}

impl unique_ptr_GeneratorSet {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_GeneratorSet_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_GeneratorSet_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eebc6(this: *mut Self) {
        Self::reset_GeneratorSet_ptr(this, std::ptr::null_mut::<GeneratorSet>());
    }

    #[inline]
    pub unsafe fn reset_GeneratorSet_ptr(this: *mut Self, __p: *mut GeneratorSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GeneratorSet> { _empty: 0, _of: std::marker::PhantomData }
                .call_GeneratorSet_ptr(tmp);
        }
    }
}

impl unique_ptr_Minimizer {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Minimizer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Minimizer_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_171b5(this: *mut Self) {
        Self::reset_Minimizer_ptr(this, std::ptr::null_mut::<Minimizer>());
    }

    #[inline]
    pub unsafe fn reset_Minimizer_ptr(this: *mut Self, __p: *mut Minimizer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Minimizer> { _empty: 0, _of: std::marker::PhantomData }.call_Minimizer_ptr(tmp);
        }
    }
}

impl unique_ptr_MutatorSet {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MutatorSet_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MutatorSet_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_68074(this: *mut Self) {
        Self::reset_MutatorSet_ptr(this, std::ptr::null_mut::<MutatorSet>());
    }

    #[inline]
    pub unsafe fn reset_MutatorSet_ptr(this: *mut Self, __p: *mut MutatorSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<MutatorSet> { _empty: 0, _of: std::marker::PhantomData }
                .call_MutatorSet_ptr(tmp);
        }
    }
}

impl unique_ptr_ReprlChild {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ReprlChild_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ReprlChild_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f390d(this: *mut Self) {
        Self::reset_ReprlChild_ptr(this, std::ptr::null_mut::<ReprlChild>());
    }

    #[inline]
    pub unsafe fn reset_ReprlChild_ptr(this: *mut Self, __p: *mut ReprlChild) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ReprlChild> { _empty: 0, _of: std::marker::PhantomData }
                .call_ReprlChild_ptr(tmp);
        }
    }
}

impl unique_ptr_ScriptRunner {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ScriptRunner_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ScriptRunner_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_372ab(this: *mut Self) {
        Self::reset_ScriptRunner_ptr(this, std::ptr::null_mut::<ScriptRunner>());
    }

    #[inline]
    pub unsafe fn reset_ScriptRunner_ptr(this: *mut Self, __p: *mut ScriptRunner) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScriptRunner> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScriptRunner_ptr(tmp);
        }
    }
}

impl unique_ptr_SyntaxChecker {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SyntaxChecker_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SyntaxChecker_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_805b8(this: *mut Self) {
        Self::reset_SyntaxChecker_ptr(this, std::ptr::null_mut::<SyntaxChecker>());
    }

    #[inline]
    pub unsafe fn reset_SyntaxChecker_ptr(this: *mut Self, __p: *mut SyntaxChecker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SyntaxChecker> { _empty: 0, _of: std::marker::PhantomData }
                .call_SyntaxChecker_ptr(tmp);
        }
    }
}

impl unique_ptr_ScopeAnalysis {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ScopeAnalysis_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ScopeAnalysis_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e7687(this: *mut Self) {
        Self::reset_ScopeAnalysis_ptr(this, std::ptr::null_mut::<ScopeAnalysis>());
    }

    #[inline]
    pub unsafe fn reset_ScopeAnalysis_ptr(this: *mut Self, __p: *mut ScopeAnalysis) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ScopeAnalysis> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScopeAnalysis_ptr(tmp);
        }
    }
}

impl unique_ptr_Tree {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Tree_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Tree_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78677(this: *mut Self) { Self::reset_Tree_ptr(this, std::ptr::null_mut::<Tree>()); }

    #[inline]
    pub unsafe fn reset_Tree_ptr(this: *mut Self, __p: *mut Tree) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Tree> { _empty: 0, _of: std::marker::PhantomData }.call_Tree_ptr(tmp);
        }
    }
}

impl unique_ptr_CallMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_5e45b(this: *mut Self) {
        Self::reset_CallMutator_ptr(this, std::ptr::null_mut::<CallMutator>());
    }

    #[inline]
    pub unsafe fn reset_CallMutator_ptr(this: *mut Self, __p: *mut CallMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_CombineMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_2ebd6(this: *mut Self) {
        Self::reset_CombineMutator_ptr(this, std::ptr::null_mut::<CombineMutator>());
    }

    #[inline]
    pub unsafe fn reset_CombineMutator_ptr(this: *mut Self, __p: *mut CombineMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CombineMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_CombineMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_DataflowReducer {
    #[inline]
    pub unsafe fn __Cr_dtor_7a51a(this: *mut Self) {
        Self::reset_DataflowReducer_ptr(this, std::ptr::null_mut::<DataflowReducer>());
    }

    #[inline]
    pub unsafe fn reset_DataflowReducer_ptr(this: *mut Self, __p: *mut DataflowReducer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DataflowReducer> { _empty: 0, _of: std::marker::PhantomData }
                .call_DataflowReducer_ptr(tmp);
        }
    }
}

impl unique_ptr_DuplicateMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_b3ef7(this: *mut Self) {
        Self::reset_DuplicateMutator_ptr(this, std::ptr::null_mut::<DuplicateMutator>());
    }

    #[inline]
    pub unsafe fn reset_DuplicateMutator_ptr(this: *mut Self, __p: *mut DuplicateMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DuplicateMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_DuplicateMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ExpressionMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_2f771(this: *mut Self) {
        Self::reset_ExpressionMutator_ptr(this, std::ptr::null_mut::<ExpressionMutator>());
    }

    #[inline]
    pub unsafe fn reset_ExpressionMutator_ptr(this: *mut Self, __p: *mut ExpressionMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExpressionMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExpressionMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ExpressionSimplifier {
    #[inline]
    pub unsafe fn __Cr_dtor_7191f(this: *mut Self) {
        Self::reset_ExpressionSimplifier_ptr(this, std::ptr::null_mut::<ExpressionSimplifier>());
    }

    #[inline]
    pub unsafe fn reset_ExpressionSimplifier_ptr(this: *mut Self, __p: *mut ExpressionSimplifier) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExpressionSimplifier> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExpressionSimplifier_ptr(tmp);
        }
    }
}

impl unique_ptr_FlagsStrategy {
    #[inline]
    pub unsafe fn __Cr_dtor_cf114(this: *mut Self) {
        Self::reset_FlagsStrategy_ptr(this, std::ptr::null_mut::<FlagsStrategy>());
    }

    #[inline]
    pub unsafe fn reset_FlagsStrategy_ptr(this: *mut Self, __p: *mut FlagsStrategy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FlagsStrategy> { _empty: 0, _of: std::marker::PhantomData }
                .call_FlagsStrategy_ptr(tmp);
        }
    }
}

impl unique_ptr_FnGenerator {
    #[inline]
    pub unsafe fn __Cr_dtor_7572a(this: *mut Self) {
        Self::reset_FnGenerator_ptr(this, std::ptr::null_mut::<FnGenerator>());
    }

    #[inline]
    pub unsafe fn reset_FnGenerator_ptr(this: *mut Self, __p: *mut FnGenerator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FnGenerator> { _empty: 0, _of: std::marker::PhantomData }
                .call_FnGenerator_ptr(tmp);
        }
    }
}

impl unique_ptr_InputMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_8ebd9(this: *mut Self) {
        Self::reset_InputMutator_ptr(this, std::ptr::null_mut::<InputMutator>());
    }

    #[inline]
    pub unsafe fn reset_InputMutator_ptr(this: *mut Self, __p: *mut InputMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InputMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_InputMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_InsertMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_78239(this: *mut Self) {
        Self::reset_InsertMutator_ptr(this, std::ptr::null_mut::<InsertMutator>());
    }

    #[inline]
    pub unsafe fn reset_InsertMutator_ptr(this: *mut Self, __p: *mut InsertMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InsertMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_InsertMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ListTrimmer {
    #[inline]
    pub unsafe fn __Cr_dtor_2977a(this: *mut Self) {
        Self::reset_ListTrimmer_ptr(this, std::ptr::null_mut::<ListTrimmer>());
    }

    #[inline]
    pub unsafe fn reset_ListTrimmer_ptr(this: *mut Self, __p: *mut ListTrimmer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ListTrimmer> { _empty: 0, _of: std::marker::PhantomData }
                .call_ListTrimmer_ptr(tmp);
        }
    }
}

impl unique_ptr_NoneStrategy {
    #[inline]
    pub unsafe fn __Cr_dtor_36702(this: *mut Self) {
        Self::reset_NoneStrategy_ptr(this, std::ptr::null_mut::<NoneStrategy>());
    }

    #[inline]
    pub unsafe fn reset_NoneStrategy_ptr(this: *mut Self, __p: *mut NoneStrategy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NoneStrategy> { _empty: 0, _of: std::marker::PhantomData }
                .call_NoneStrategy_ptr(tmp);
        }
    }
}

impl unique_ptr_OperationMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_694b9(this: *mut Self) {
        Self::reset_OperationMutator_ptr(this, std::ptr::null_mut::<OperationMutator>());
    }

    #[inline]
    pub unsafe fn reset_OperationMutator_ptr(this: *mut Self, __p: *mut OperationMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OperationMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_OperationMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ProductiveSeeds {
    #[inline]
    pub unsafe fn __Cr_dtor_1ebe8(this: *mut Self) {
        Self::reset_ProductiveSeeds_ptr(this, std::ptr::null_mut::<ProductiveSeeds>());
    }

    #[inline]
    pub unsafe fn reset_ProductiveSeeds_ptr(this: *mut Self, __p: *mut ProductiveSeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProductiveSeeds> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProductiveSeeds_ptr(tmp);
        }
    }
}

impl unique_ptr_RarityPartners {
    #[inline]
    pub unsafe fn __Cr_dtor_7d362(this: *mut Self) {
        Self::reset_RarityPartners_ptr(this, std::ptr::null_mut::<RarityPartners>());
    }

    #[inline]
    pub unsafe fn reset_RarityPartners_ptr(this: *mut Self, __p: *mut RarityPartners) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RarityPartners> { _empty: 0, _of: std::marker::PhantomData }
                .call_RarityPartners_ptr(tmp);
        }
    }
}

impl unique_ptr_RaritySeeds {
    #[inline]
    pub unsafe fn __Cr_dtor_b305f(this: *mut Self) {
        Self::reset_RaritySeeds_ptr(this, std::ptr::null_mut::<RaritySeeds>());
    }

    #[inline]
    pub unsafe fn reset_RaritySeeds_ptr(this: *mut Self, __p: *mut RaritySeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RaritySeeds> { _empty: 0, _of: std::marker::PhantomData }
                .call_RaritySeeds_ptr(tmp);
        }
    }
}

impl unique_ptr_RecencySeeds {
    #[inline]
    pub unsafe fn __Cr_dtor_72d82(this: *mut Self) {
        Self::reset_RecencySeeds_ptr(this, std::ptr::null_mut::<RecencySeeds>());
    }

    #[inline]
    pub unsafe fn reset_RecencySeeds_ptr(this: *mut Self, __p: *mut RecencySeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RecencySeeds> { _empty: 0, _of: std::marker::PhantomData }
                .call_RecencySeeds_ptr(tmp);
        }
    }
}

impl unique_ptr_RemoveMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_6cbab(this: *mut Self) {
        Self::reset_RemoveMutator_ptr(this, std::ptr::null_mut::<RemoveMutator>());
    }

    #[inline]
    pub unsafe fn reset_RemoveMutator_ptr(this: *mut Self, __p: *mut RemoveMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RemoveMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_RemoveMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ReorderMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_f0555(this: *mut Self) {
        Self::reset_ReorderMutator_ptr(this, std::ptr::null_mut::<ReorderMutator>());
    }

    #[inline]
    pub unsafe fn reset_ReorderMutator_ptr(this: *mut Self, __p: *mut ReorderMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ReorderMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_ReorderMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_SpliceMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_a049e(this: *mut Self) {
        Self::reset_SpliceMutator_ptr(this, std::ptr::null_mut::<SpliceMutator>());
    }

    #[inline]
    pub unsafe fn reset_SpliceMutator_ptr(this: *mut Self, __p: *mut SpliceMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SpliceMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_SpliceMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_StatementRemover {
    #[inline]
    pub unsafe fn __Cr_dtor_d7dca(this: *mut Self) {
        Self::reset_StatementRemover_ptr(this, std::ptr::null_mut::<StatementRemover>());
    }

    #[inline]
    pub unsafe fn reset_StatementRemover_ptr(this: *mut Self, __p: *mut StatementRemover) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StatementRemover> { _empty: 0, _of: std::marker::PhantomData }
                .call_StatementRemover_ptr(tmp);
        }
    }
}

impl unique_ptr_TournamentSeeds {
    #[inline]
    pub unsafe fn __Cr_dtor_27227(this: *mut Self) {
        Self::reset_TournamentSeeds_ptr(this, std::ptr::null_mut::<TournamentSeeds>());
    }

    #[inline]
    pub unsafe fn reset_TournamentSeeds_ptr(this: *mut Self, __p: *mut TournamentSeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TournamentSeeds> { _empty: 0, _of: std::marker::PhantomData }
                .call_TournamentSeeds_ptr(tmp);
        }
    }
}

impl unique_ptr_Truncator {
    #[inline]
    pub unsafe fn __Cr_dtor_8a3da(this: *mut Self) {
        Self::reset_Truncator_ptr(this, std::ptr::null_mut::<Truncator>());
    }

    #[inline]
    pub unsafe fn reset_Truncator_ptr(this: *mut Self, __p: *mut Truncator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Truncator> { _empty: 0, _of: std::marker::PhantomData }.call_Truncator_ptr(tmp);
        }
    }
}

impl unique_ptr_UniformPartners {
    #[inline]
    pub unsafe fn __Cr_dtor_db769(this: *mut Self) {
        Self::reset_UniformPartners_ptr(this, std::ptr::null_mut::<UniformPartners>());
    }

    #[inline]
    pub unsafe fn reset_UniformPartners_ptr(this: *mut Self, __p: *mut UniformPartners) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UniformPartners> { _empty: 0, _of: std::marker::PhantomData }
                .call_UniformPartners_ptr(tmp);
        }
    }
}

impl unique_ptr_UniformSeeds {
    #[inline]
    pub unsafe fn __Cr_dtor_8404d(this: *mut Self) {
        Self::reset_UniformSeeds_ptr(this, std::ptr::null_mut::<UniformSeeds>());
    }

    #[inline]
    pub unsafe fn reset_UniformSeeds_ptr(this: *mut Self, __p: *mut UniformSeeds) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UniformSeeds> { _empty: 0, _of: std::marker::PhantomData }
                .call_UniformSeeds_ptr(tmp);
        }
    }
}

impl unique_ptr_Unwrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_2877e(this: *mut Self) {
        Self::reset_Unwrapper_ptr(this, std::ptr::null_mut::<Unwrapper>());
    }

    #[inline]
    pub unsafe fn reset_Unwrapper_ptr(this: *mut Self, __p: *mut Unwrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Unwrapper> { _empty: 0, _of: std::marker::PhantomData }.call_Unwrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_WrapMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_3913a(this: *mut Self) {
        Self::reset_WrapMutator_ptr(this, std::ptr::null_mut::<WrapMutator>());
    }

    #[inline]
    pub unsafe fn reset_WrapMutator_ptr(this: *mut Self, __p: *mut WrapMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WrapMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_WrapMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ExploreMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_41a0f(this: *mut Self) {
        Self::reset_ExploreMutator_ptr(this, std::ptr::null_mut::<ExploreMutator>());
    }

    #[inline]
    pub unsafe fn reset_ExploreMutator_ptr(this: *mut Self, __p: *mut ExploreMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExploreMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExploreMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_Generator {
    #[inline]
    pub unsafe fn __Cr_dtor_39876(this: *mut Self) {
        Self::reset_Generator_ptr(this, std::ptr::null_mut::<Generator>());
    }

    #[inline]
    pub unsafe fn reset_Generator_ptr(this: *mut Self, __p: *mut Generator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Generator> { _empty: 0, _of: std::marker::PhantomData }.call_Generator_ptr(tmp);
        }
    }
}

impl unique_ptr_Mutator {
    #[inline]
    pub unsafe fn __Cr_dtor_e50bf(this: *mut Self) { Self::reset_Mutator_ptr(this, std::ptr::null_mut::<Mutator>()); }

    #[inline]
    pub unsafe fn reset_Mutator_ptr(this: *mut Self, __p: *mut Mutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Mutator> { _empty: 0, _of: std::marker::PhantomData }.call_Mutator_ptr(tmp);
        }
    }
}

impl unique_ptr_ProbingMutator {
    #[inline]
    pub unsafe fn __Cr_dtor_2f735(this: *mut Self) {
        Self::reset_ProbingMutator_ptr(this, std::ptr::null_mut::<ProbingMutator>());
    }

    #[inline]
    pub unsafe fn reset_ProbingMutator_ptr(this: *mut Self, __p: *mut ProbingMutator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ProbingMutator> { _empty: 0, _of: std::marker::PhantomData }
                .call_ProbingMutator_ptr(tmp);
        }
    }
}

impl unique_ptr_Program {
    #[inline]
    pub unsafe fn __Cr_dtor_db345(this: *mut Self) { Self::reset_Program_ptr(this, std::ptr::null_mut::<Program>()); }

    #[inline]
    pub unsafe fn reset_Program_ptr(this: *mut Self, __p: *mut Program) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Program> { _empty: 0, _of: std::marker::PhantomData }.call_Program_ptr(tmp);
        }
    }
}

impl unique_ptr_Reducer {
    #[inline]
    pub unsafe fn __Cr_dtor_2c657(this: *mut Self) { Self::reset_Reducer_ptr(this, std::ptr::null_mut::<Reducer>()); }

    #[inline]
    pub unsafe fn reset_Reducer_ptr(this: *mut Self, __p: *mut Reducer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Reducer> { _empty: 0, _of: std::marker::PhantomData }.call_Reducer_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_Impl_e19e3 {
    #[inline]
    pub unsafe fn __Cr_dtor_d53d4(this: *mut Self) {
        Self::__Cr_reset_Impl_ptr_f4ec5(this, std::ptr::null_mut::<SyntaxChecker_Impl>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Impl_ptr_f4ec5(this: *mut Self, __p: *mut SyntaxChecker_Impl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SyntaxChecker_Impl> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Impl_ptr_const_7223d(tmp);
        }
    }
}

impl unique_ptr_Worker {
    #[inline]
    pub unsafe fn __Cr_dtor_3e2e4(this: *mut Self) { Self::reset_Worker_ptr(this, std::ptr::null_mut::<Worker>()); }

    #[inline]
    pub unsafe fn reset_Worker_ptr(this: *mut Self, __p: *mut Worker) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Worker> { _empty: 0, _of: std::marker::PhantomData }.call_Worker_ptr(tmp);
        }
    }
}

impl unique_ptr_5867 {
    #[inline]
    pub unsafe fn __Cr_dtor_128e0(this: *mut Self) {
        Self::reset___hash_node_2135_ptr(
            this,
            std::ptr::null_mut::<__hash_node<__hash_value_type_string_Action, pair_const_string_Action>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_2135_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_string_Action, pair_const_string_Action>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_e982>::call___hash_node_2135_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9338 {
    #[inline]
    pub unsafe fn __Cr_dtor_111f1(this: *mut Self) {
        Self::reset___hash_node_bf56_ptr(
            this,
            std::ptr::null_mut::<
                __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_bf56_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_5b20>::call___hash_node_bf56_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_67ba {
    #[inline]
    pub unsafe fn __Cr_dtor_39202(this: *mut Self) {
        Self::reset___tree_node_baff_ptr(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_baff_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_usize, pair_const_string_map_string_usize>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_2146>::call___tree_node_baff_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c19f {
    #[inline]
    pub unsafe fn __Cr_dtor_ac4c4(this: *mut Self) {
        Self::reset___tree_node_2050_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_2050_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_vector_Hit, pair_const_string_vector_Hit>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_e372>::call___tree_node_2050_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b877 {
    #[inline]
    pub unsafe fn __Cr_dtor_97dc1(this: *mut Self) {
        Self::reset___tree_node_87f1_ptr(this, std::ptr::null_mut::<__tree_node_87f1>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_87f1_ptr(this: *mut Self, __p: *mut __tree_node_87f1) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_87f1>>::call___tree_node_87f1_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl rt::Destroy for unique_ptr_atomic_usize_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_atomic_usize_array) { unique_ptr_atomic_usize_array::__Cr_dtor_1d923(this) }
}

#[inline]
pub unsafe fn make_unique_CallMutator_0() -> unique_ptr_CallMutator {
    let p_1 = rt::operator_new(size_of::<CallMutator>()) as *mut CallMutator;
    CallMutator::ctor(p_1);
    unique_ptr_CallMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_CombineMutator_0() -> unique_ptr_CombineMutator {
    let p_1 = rt::operator_new(size_of::<CombineMutator>()) as *mut CombineMutator;
    CombineMutator::ctor(p_1);
    unique_ptr_CombineMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DataflowReducer_0() -> unique_ptr_DataflowReducer {
    let p_1 = rt::operator_new(size_of::<DataflowReducer>()) as *mut DataflowReducer;
    DataflowReducer::ctor(p_1);
    unique_ptr_DataflowReducer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DuplicateMutator_0() -> unique_ptr_DuplicateMutator {
    let p_1 = rt::operator_new(size_of::<DuplicateMutator>()) as *mut DuplicateMutator;
    DuplicateMutator::ctor(p_1);
    unique_ptr_DuplicateMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExpressionMutator_0() -> unique_ptr_ExpressionMutator {
    let p_1 = rt::operator_new(size_of::<ExpressionMutator>()) as *mut ExpressionMutator;
    ExpressionMutator::ctor(p_1);
    unique_ptr_ExpressionMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExpressionSimplifier_0() -> unique_ptr_ExpressionSimplifier {
    let p_1 = rt::operator_new(size_of::<ExpressionSimplifier>()) as *mut ExpressionSimplifier;
    ExpressionSimplifier::ctor(p_1);
    unique_ptr_ExpressionSimplifier::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_FlagsStrategy_Settings_0(__args: *mut FlagsStrategy_Settings) -> unique_ptr_FlagsStrategy {
    unique_ptr_FlagsStrategy::new_165(rt::new_at(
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
    __args_5: *mut Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
) -> unique_ptr_FnGenerator {
    rt::temp!(t_2, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<FnGenerator>()) as *mut FnGenerator;
    <basic_string<i8>>::ctor_0(t_2.p(), __args, rt::zeroed!(allocator<i8>));
    FnGenerator::ctor(
        p_1,
        t_2.live(),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*__args_2),
        *__args_3,
        *__args_4,
        *__args_5,
    );
    unique_ptr_FnGenerator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_InputMutator_0() -> unique_ptr_InputMutator {
    let p_1 = rt::operator_new(size_of::<InputMutator>()) as *mut InputMutator;
    InputMutator::ctor(p_1);
    unique_ptr_InputMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_InsertMutator_06ce(
    __args: *const [i8; 10],
    __args_2: *const [i8; 62],
    __args_3: *mut i32,
    __args_4: *mut vector_string,
    __args_5: *mut bool,
) -> unique_ptr_InsertMutator {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_string);
    let p_1 = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::ctor(
        p_1,
        t_2.live(),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_3.p() = vector_string::__Cr_new_T_8c437(__args_4);
            t_3.live()
        },
        *__args_5,
        1,
        2,
        false,
        1,
        false,
    );
    unique_ptr_InsertMutator::new_165(p_1)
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
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_string);
    let p_1 = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::ctor(
        p_1,
        t_2.live(),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_3.p() = vector_string::__Cr_new_T_8c437(__args_4);
            t_3.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
    );
    unique_ptr_InsertMutator::new_165(p_1)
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
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_string);
    let p_1 = rt::operator_new(size_of::<InsertMutator>()) as *mut InsertMutator;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    InsertMutator::ctor(
        p_1,
        t_2.live(),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__args_2 as *const i8),
        *__args_3 as f64,
        {
            *t_3.p() = vector_string::__Cr_new_T_8c437(__args_4);
            t_3.live()
        },
        *__args_5,
        *__args_6,
        *__args_7,
        *__args_8,
        *__args_9,
        false,
    );
    unique_ptr_InsertMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ListTrimmer_0() -> unique_ptr_ListTrimmer {
    let p_1 = rt::operator_new(size_of::<ListTrimmer>()) as *mut ListTrimmer;
    ListTrimmer::ctor(p_1);
    unique_ptr_ListTrimmer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_OperationMutator_0() -> unique_ptr_OperationMutator {
    let p_1 = rt::operator_new(size_of::<OperationMutator>()) as *mut OperationMutator;
    OperationMutator::ctor(p_1);
    unique_ptr_OperationMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_RemoveMutator_0() -> unique_ptr_RemoveMutator {
    let p_1 = rt::operator_new(size_of::<RemoveMutator>()) as *mut RemoveMutator;
    RemoveMutator::ctor(p_1);
    unique_ptr_RemoveMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ReorderMutator_0() -> unique_ptr_ReorderMutator {
    let p_1 = rt::operator_new(size_of::<ReorderMutator>()) as *mut ReorderMutator;
    ReorderMutator::ctor(p_1);
    unique_ptr_ReorderMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SpliceMutator_0() -> unique_ptr_SpliceMutator {
    let p_1 = rt::operator_new(size_of::<SpliceMutator>()) as *mut SpliceMutator;
    SpliceMutator::ctor(p_1);
    unique_ptr_SpliceMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StatementRemover_0() -> unique_ptr_StatementRemover {
    let p_1 = rt::operator_new(size_of::<StatementRemover>()) as *mut StatementRemover;
    StatementRemover::ctor(p_1);
    unique_ptr_StatementRemover::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Truncator_0() -> unique_ptr_Truncator {
    let p_1 = rt::operator_new(size_of::<Truncator>()) as *mut Truncator;
    Truncator::ctor(p_1);
    unique_ptr_Truncator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Unwrapper_0() -> unique_ptr_Unwrapper {
    let p_1 = rt::operator_new(size_of::<Unwrapper>()) as *mut Unwrapper;
    Unwrapper::ctor(p_1);
    unique_ptr_Unwrapper::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_WrapMutator_0() -> unique_ptr_WrapMutator {
    let p_1 = rt::operator_new(size_of::<WrapMutator>()) as *mut WrapMutator;
    WrapMutator::ctor(p_1);
    unique_ptr_WrapMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_c558(
    __args: *const [i8; 10],
    __args_2: *mut vector_pair_string_f64,
    __args_3: *mut AdaptiveSelector_Settings<Generator>,
) -> unique_ptr_AdaptiveSelector_Generator {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<AdaptiveSelector<Generator>>()) as *mut AdaptiveSelector<Generator>;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    AdaptiveSelector::<Generator>::redline_ctor_string_vector_pair_string_f64_Settings_ref_2fd05(
        p_1,
        t_2.live(),
        {
            *t_3.p() = vector_pair_string_f64::__Cr_new_T_8c437(__args_2);
            t_3.live()
        },
        __args_3,
    );
    unique_ptr_AdaptiveSelector_Generator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_46b6(
    __args: *const [i8; 8],
    __args_2: *mut vector_pair_string_f64,
    __args_3: *mut AdaptiveSelector_Settings<Mutator>,
) -> unique_ptr_AdaptiveSelector_Mutator {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<AdaptiveSelector<Mutator>>()) as *mut AdaptiveSelector<Mutator>;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    AdaptiveSelector::<Mutator>::redline_ctor_string_vector_pair_string_f64_Settings_ref_38971(
        p_1,
        t_2.live(),
        {
            *t_3.p() = vector_pair_string_f64::__Cr_new_T_8c437(__args_2);
            t_3.live()
        },
        __args_3,
    );
    unique_ptr_AdaptiveSelector_Mutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Corpus_5a6b(
    __args: *mut unique_ptr_Selector_const_Program,
    __args_2: *mut unique_ptr_Selector_const_Program,
) -> unique_ptr_Corpus {
    let p_1 = rt::operator_new(size_of::<Corpus>()) as *mut Corpus;
    Corpus::ctor(p_1, unique_ptr_Selector_const_Program::new(__args), unique_ptr_Selector_const_Program::new(__args_2));
    unique_ptr_Corpus::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExploreMutator_0() -> unique_ptr_ExploreMutator {
    let p_1 = rt::operator_new(size_of::<ExploreMutator>()) as *mut ExploreMutator;
    ExploreMutator::ctor(p_1);
    unique_ptr_ExploreMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_FeatureWeights_0() -> unique_ptr_FeatureWeights {
    let p_1 = rt::operator_new(size_of::<FeatureWeights>()) as *mut FeatureWeights;
    FeatureWeights::ctor(p_1);
    unique_ptr_FeatureWeights::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Minimizer_0(options: MinimizerOptions) -> unique_ptr_Minimizer {
    let p_1 = rt::operator_new(size_of::<Minimizer>()) as *mut Minimizer;
    Minimizer::ctor(p_1, options);
    unique_ptr_Minimizer::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ProbingMutator_0() -> unique_ptr_ProbingMutator {
    let p_1 = rt::operator_new(size_of::<ProbingMutator>()) as *mut ProbingMutator;
    ProbingMutator::ctor(p_1);
    unique_ptr_ProbingMutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SyntaxChecker_0() -> unique_ptr_SyntaxChecker {
    let p_1 = rt::operator_new(size_of::<SyntaxChecker>()) as *mut SyntaxChecker;
    SyntaxChecker::ctor(p_1);
    unique_ptr_SyntaxChecker::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_7a94(
    __args: *const [i8; 10],
    __args_2: *mut vector_pair_string_f64,
) -> unique_ptr_WeightedSelector_Generator {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<WeightedSelector<Generator>>()) as *mut WeightedSelector<Generator>;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    WeightedSelector::<Generator>::redline_ctor_string_vector_pair_string_f64_c6741(p_1, t_2.live(), {
        *t_3.p() = vector_pair_string_f64::__Cr_new_T_8c437(__args_2);
        t_3.live()
    });
    unique_ptr_WeightedSelector_Generator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_e76b(
    __args: *const [i8; 8],
    __args_2: *mut vector_pair_string_f64,
) -> unique_ptr_WeightedSelector_Mutator {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, vector_pair_string_f64);
    let p_1 = rt::operator_new(size_of::<WeightedSelector<Mutator>>()) as *mut WeightedSelector<Mutator>;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    WeightedSelector::<Mutator>::redline_ctor_string_vector_pair_string_f64_dd828(p_1, t_2.live(), {
        *t_3.p() = vector_pair_string_f64::__Cr_new_T_8c437(__args_2);
        t_3.live()
    });
    unique_ptr_WeightedSelector_Mutator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Worker_0(fuzzer: *mut Fuzzer, id: i32) -> unique_ptr_Worker {
    let p_1 = rt::operator_new(size_of::<Worker>()) as *mut Worker;
    Worker::ctor(p_1, fuzzer, id);
    unique_ptr_Worker::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ScopeAnalysis_0() -> unique_ptr_ScopeAnalysis {
    let p_1 = rt::operator_new(size_of::<ScopeAnalysis>()) as *mut ScopeAnalysis;
    ScopeAnalysis::ctor(p_1);
    unique_ptr_ScopeAnalysis::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_atomic_usize_array_0(__n: usize) -> unique_ptr_atomic_usize_array {
    let p_1 = rt::operator_new(rt::array_size::<atomic_usize>(__n, 0)) as *mut atomic_usize;
    rt::construct_array(p_1, __n, |e_2| *e_2 = atomic_usize::__Cr_new_7b0b1());
    unique_ptr_atomic_usize_array::new___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p_1, __n)
}
