// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::experimental::redline::commands::minimize_command::{
    Run_Lambda_254, Run_Lambda_265, Run_Lambda_282, Run_Lambda_290,
};
use crate::experimental::redline::commands::roundtrip_command::Harness_Run_Lambda;
use crate::experimental::redline::commands::selftest_command::{
    RunCoverageCounterChecks_Lambda_897, RunD8FlagProfileChecks_Lambda_call_Lambda, RunSelftest_Lambda_1274,
};
use crate::experimental::redline::commands::selftest_selection::{
    CheckAdaptiveWindow_Lambda_541, CheckAdaptiveWindow_Lambda_556, CheckAdaptiveWindow_Lambda_563, FakeComponent,
    RunNodeKindChecks_Lambda_1144, UngeneratedKind,
};
use crate::experimental::redline::commands::shell_command::{
    Shell_Reduce_Lambda_1002, Shell_Reduce_Lambda_1016, Shell_Reduce_Lambda_1027, Shell_Reduce_Lambda_992,
};
use crate::experimental::redline::core_::builder::{AddPrivateNames_Lambda, Builder_Slot, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::environment_typed::Environment_AddTypedModel_Lambda_707;
use crate::experimental::redline::core_::program::{Program, Program_scopes_Lambda};
use crate::experimental::redline::core_::selection::{ParamSpec, Selector_PickRelated_Lambda};
use crate::experimental::redline::corpus::corpus::{
    Corpus_PickPartner_Lambda, Corpus_Pick_Lambda, RarityState_AddFavored_Lambda,
};
use crate::experimental::redline::engine::amplifier::FlagsStrategy_Read_Lambda;
use crate::experimental::redline::engine::d8_flags::{
    ContainsFlag_Lambda, SanitizeD8Flags_Lambda_477, SanitizeD8Flags_Lambda_582, SanitizeD8Flags_Lambda_586,
    SanitizeD8Flags_Lambda_call_Lambda_495, SanitizeD8Flags_Lambda_call_Lambda_500,
};
use crate::experimental::redline::engine::fuzzer::{
    Fuzzer_KeepFocused_Lambda, Fuzzer_RecordTargetFlags_Lambda, Fuzzer_TargetFlagEntry, Worker_Commit_Lambda_1073,
    Worker_FuzzOne_Lambda, Worker_Launch_Lambda, Worker_ProcessCrash_Lambda_1600, Worker_ProcessCrash_Lambda_1625,
    Worker_Start_Lambda, Worker_TargetFeatures_Lambda,
};
use crate::experimental::redline::exec::reprl::InitializeProcessOnce_Lambda;
use crate::experimental::redline::fast::ast::{Node, Statement};
use crate::experimental::redline::fast::scope::{Binding, Scope, ScopeAnalysis_Dump_Lambda, ScopeAnalysis_VisibleAt_Lambda};
use crate::experimental::redline::generators::api_generators::HideEnclosingFunctions_Lambda;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{
    GenJitOptimize_Lambda_2037, GenLazyDeopt_Lambda_2598, GeneratorSet_CreateDefault_Lambda, GeneratorSet_Pick_Lambda,
};
use crate::experimental::redline::generators::members::{
    ClassMemberPlan_Member, GenClassMember_Lambda_1120, GenClassMember_Lambda_1125, IsIndexName_Lambda,
    OwnPrivateField_Lambda, RecordClassKeys_Lambda, ScopedPrivateNames_ctor_Lambda, ThisStore_Lambda,
};
use crate::experimental::redline::minimizer::minimizer::RemoveEmptyStatements_Lambda;
use crate::experimental::redline::mutators::explore::{
    ExploreMutator_Mutate_Lambda, RuntimeAssistedMutator_FindProbe_Lambda,
};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::mutators::{
    CallMutator_Mutate_Lambda, ExpressionMutator_MutateAccessor_Lambda, InputMutator_Mutate_Lambda,
    InsertMutator_PickGenerator_Lambda, MutatorSet_Pick_Lambda, OperationMutator_Mutate_Lambda,
    RemoveMutator_RemoveElement_Lambda, SpliceMutator_Mutate_Lambda,
};
use crate::experimental::redline::mutators::probing::{ProbingMutator_Mutate_Lambda_197, ProbingMutator_Mutate_Lambda_250};
use crate::lib::__algorithm::all_of::__all_of_4965_Lambda;
use crate::lib::__algorithm::find::{__find_generic_6c43_Lambda, __find_generic_const_string_ptr_7c73_Lambda};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::invoke::{__invoke_void_return_wrapper, __invoke_void_return_wrapper_void_1};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_Expression_ptr_1a37f, __Cr_vector_Statement_ptr_35b77, vector_string};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_4e053(
    __args: *mut Run_Lambda_254,
    __args_2: *const basic_string<i8>,
) -> bool {
    Run_Lambda_254::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_92eba(
    __args: *mut Run_Lambda_265,
    __args_2: *const basic_string<i8>,
) -> bool {
    Run_Lambda_265::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_2b1dd(
    __args: *mut Run_Lambda_282,
    __args_2: *const basic_string<i8>,
) -> bool {
    Run_Lambda_282::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ffe11(
    __args: *mut Run_Lambda_290,
    __args_2: *const basic_string<i8>,
) -> bool {
    Run_Lambda_290::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_cf019(__args: *mut Harness_Run_Lambda) {
    Harness_Run_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d6d04(
    ret: *mut vector_string,
    __args: *mut RunSelftest_Lambda_1274,
) {
    RunSelftest_Lambda_1274::call(ret, __args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_2be32(
    __args: *mut RunCoverageCounterChecks_Lambda_897,
    __args_2: *const basic_string<i8>,
) -> bool {
    RunCoverageCounterChecks_Lambda_897::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ptr_ref(
    __args: *mut RunD8FlagProfileChecks_Lambda_call_Lambda,
    __args_2: *const i8,
) -> bool {
    RunD8FlagProfileChecks_Lambda_call_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_UngeneratedKind_ref(
    __args: *mut RunNodeKindChecks_Lambda_1144,
    __args_2: UngeneratedKind,
) -> bool {
    RunNodeKindChecks_Lambda_1144::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7039(__args: *mut CheckAdaptiveWindow_Lambda_541) -> usize {
    CheckAdaptiveWindow_Lambda_541::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_88_b7b85(
    __args: *mut CheckAdaptiveWindow_Lambda_556,
    __args_2: *const FakeComponent,
) -> bool {
    CheckAdaptiveWindow_Lambda_556::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_88_1922e(
    __args: *mut CheckAdaptiveWindow_Lambda_563,
    __args_2: *const FakeComponent,
) -> bool {
    CheckAdaptiveWindow_Lambda_563::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_80e97(
    __args: *mut Shell_Reduce_Lambda_1002,
    __args_2: *const basic_string<i8>,
) -> bool {
    Shell_Reduce_Lambda_1002::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b4d7(
    __args: *mut Shell_Reduce_Lambda_1016,
    __args_2: *const basic_string<i8>,
) -> bool {
    Shell_Reduce_Lambda_1016::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_78af2(
    __args: *mut Shell_Reduce_Lambda_1027,
    __args_2: *const basic_string<i8>,
) -> bool {
    Shell_Reduce_Lambda_1027::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_da1bf(
    __args: *mut Shell_Reduce_Lambda_992,
    __args_2: *const basic_string<i8>,
) -> bool {
    Shell_Reduce_Lambda_992::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_d8e53(
    __args: *mut AddPrivateNames_Lambda,
    __args_2: *mut PrivateName,
) -> bool {
    AddPrivateNames_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_BuiltinFunction_ref(
    __args: *mut Environment_AddTypedModel_Lambda_707,
    __args_2: *mut BuiltinFunction,
) -> bool {
    Environment_AddTypedModel_Lambda_707::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_85fa6(__args: *mut Program_scopes_Lambda) {
    Program_scopes_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Program_ref_Lambda_ref_Program_ref_88_e531b(
    __args: *mut Selector_PickRelated_Lambda<Program, *const Program>,
    __args_2: *const Program,
) -> bool {
    Selector_PickRelated_Lambda::<Program, *const Program>::call_Program_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_usize_ref(__args: *mut RarityState_AddFavored_Lambda, __args_2: usize) -> bool {
    RarityState_AddFavored_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Program_ref_Lambda_ref_Program_ref_88_777ea(
    __args: *mut Corpus_Pick_Lambda,
    __args_2: *const Program,
) -> bool {
    Corpus_Pick_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Program_ref_Lambda_ref_Program_ref_88_1ef0b(
    __args: *mut Corpus_PickPartner_Lambda,
    __args_2: *const Program,
) -> bool {
    Corpus_PickPartner_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ParamSpec_ref(
    __args: *mut FlagsStrategy_Read_Lambda,
    __args_2: *const ParamSpec,
) -> bool {
    FlagsStrategy_Read_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_7c615(
    __args: *mut ContainsFlag_Lambda,
    __args_2: *const basic_string<i8>,
) -> bool {
    ContainsFlag_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6951d(
    __args: *mut SanitizeD8Flags_Lambda_477,
    __args_2: *mut basic_string<i8>,
) -> bool {
    SanitizeD8Flags_Lambda_477::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_328fc(
    __args: *mut SanitizeD8Flags_Lambda_call_Lambda_495,
    __args_2: *mut basic_string<i8>,
) -> bool {
    SanitizeD8Flags_Lambda_call_Lambda_495::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ca84b(
    __args: *mut SanitizeD8Flags_Lambda_call_Lambda_500,
    __args_2: *mut basic_string<i8>,
) -> bool {
    SanitizeD8Flags_Lambda_call_Lambda_500::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b1b8(
    __args: *mut SanitizeD8Flags_Lambda_582,
    __args_2: *mut basic_string<i8>,
) -> bool {
    SanitizeD8Flags_Lambda_582::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_652f3(
    __args: *mut SanitizeD8Flags_Lambda_586,
    __args_2: *mut basic_string<i8>,
) -> bool {
    SanitizeD8Flags_Lambda_586::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_1339a(
    __args: *mut Worker_Commit_Lambda_1073,
    __args_2: *const basic_string<i8>,
) -> bool {
    Worker_Commit_Lambda_1073::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3f932(ret: *mut vector_string, __args: *mut Worker_Start_Lambda) {
    Worker_Start_Lambda::call(ret, __args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ab90d(__args: *mut Worker_Launch_Lambda) {
    Worker_Launch_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ebd76(__args: *mut Worker_ProcessCrash_Lambda_1600) -> bool {
    Worker_ProcessCrash_Lambda_1600::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_5b5fe(
    __args: *mut Worker_ProcessCrash_Lambda_1625,
    __args_2: *const basic_string<i8>,
) -> bool {
    Worker_ProcessCrash_Lambda_1625::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_50969(
    __args: *mut Fuzzer_KeepFocused_Lambda,
    __args_2: u32,
) -> bool {
    Fuzzer_KeepFocused_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_93a1(
    __args: *mut Fuzzer_RecordTargetFlags_Lambda,
    __args_2: *mut Fuzzer_TargetFlagEntry,
    __args_3: *mut Fuzzer_TargetFlagEntry,
) -> bool {
    Fuzzer_RecordTargetFlags_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_4ed18(
    __args: *mut Worker_TargetFeatures_Lambda,
    __args_2: u32,
) -> bool {
    Worker_TargetFeatures_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cddb9(__args: *mut Worker_FuzzOne_Lambda) {
    Worker_FuzzOne_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8773b(__args: *mut InitializeProcessOnce_Lambda) {
    InitializeProcessOnce_Lambda::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Binding_ptr_ref(
    __args: *mut ScopeAnalysis_VisibleAt_Lambda,
    __args_2: *mut Binding,
) -> bool {
    ScopeAnalysis_VisibleAt_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_const_Scope_ptr_i32(
    __args: *mut ScopeAnalysis_Dump_Lambda,
    __args_2: *const Scope,
    __args_3: i32,
) {
    ScopeAnalysis_Dump_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Variable_ref(
    __args: *mut HideEnclosingFunctions_Lambda,
    __args_2: *mut Variable,
) -> bool {
    HideEnclosingFunctions_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_694ba(
    ret: *mut __Cr_vector_Expression_ptr_1a37f,
    __args: *mut GenJitOptimize_Lambda_2037,
) {
    GenJitOptimize_Lambda_2037::call(ret, __args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d1338(
    ret: *mut __Cr_vector_Expression_ptr_1a37f,
    __args: *mut GenLazyDeopt_Lambda_2598,
) {
    GenLazyDeopt_Lambda_2598::call(ret, __args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_345f(
    __args: *mut GeneratorSet_CreateDefault_Lambda,
    __args_2: *const i8,
    __args_3: *const i8,
    __args_4: f64,
    __args_5: u32,
    __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
) {
    GeneratorSet_CreateDefault_Lambda::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_88_9dea8(
    __args: *mut GeneratorSet_Pick_Lambda,
    __args_2: *const Generator,
) -> bool {
    GeneratorSet_Pick_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_326c7(
    __args: *mut GenClassMember_Lambda_1120,
    __args_2: *mut PrivateName,
) -> bool {
    GenClassMember_Lambda_1120::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_ae41b(
    __args: *mut GenClassMember_Lambda_1125,
    __args_2: *mut PrivateName,
) -> bool {
    GenClassMember_Lambda_1125::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_a9d76(
    __args: *mut OwnPrivateField_Lambda,
    __args_2: *const ClassMemberPlan_Member,
) -> bool {
    OwnPrivateField_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_66957(
    __args: *mut ThisStore_Lambda,
    __args_2: *const ClassMemberPlan_Member,
) -> bool {
    ThisStore_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_7a9d0(
    __args: *mut ScopedPrivateNames_ctor_Lambda,
    __args_2: *const PrivateName,
) -> bool {
    ScopedPrivateNames_ctor_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_521a6(
    __args: *mut IsIndexName_Lambda,
    __args_2: i8,
) -> bool {
    IsIndexName_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_KnownKey_ref(__args: *mut RecordClassKeys_Lambda, __args_2: *mut KnownKey) -> bool {
    RecordClassKeys_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Statement_ptr_ref(
    __args: *mut RemoveEmptyStatements_Lambda,
    __args_2: *mut Statement,
) -> bool {
    RemoveEmptyStatements_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_f2800(
    __args: *mut RuntimeAssistedMutator_FindProbe_Lambda,
    __args_2: *mut Node,
) -> bool {
    RuntimeAssistedMutator_FindProbe_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7eff(
    __args: *mut ExploreMutator_Mutate_Lambda,
    __args_2: *const pair<Builder_Slot, *mut Statement>,
    __args_3: *mut pair<Builder_Slot, *mut Statement>,
) -> bool {
    ExploreMutator_Mutate_Lambda::call_ed11(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cc0f(
    __args: *mut ExploreMutator_Mutate_Lambda,
    __args_2: *mut pair<Builder_Slot, *mut Statement>,
    __args_3: *const pair<Builder_Slot, *mut Statement>,
) -> bool {
    ExploreMutator_Mutate_Lambda::call_ed11(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_88_c9251(
    __args: *mut InsertMutator_PickGenerator_Lambda,
    __args_2: *const Generator,
) -> bool {
    InsertMutator_PickGenerator_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_8fee8(
    __args: *mut ExpressionMutator_MutateAccessor_Lambda,
    __args_2: *mut Node,
) -> bool {
    ExpressionMutator_MutateAccessor_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_5cc21(
    __args: *mut CallMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    CallMutator_Mutate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_d7e1f(
    __args: *mut SpliceMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    SpliceMutator_Mutate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Mutator_ref(__args: *mut MutatorSet_Pick_Lambda, __args_2: *const Mutator) -> bool {
    MutatorSet_Pick_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_6b732(
    __args: *mut OperationMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    OperationMutator_Mutate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_822b4(
    __args: *mut InputMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    InputMutator_Mutate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_1c8e2(
    __args: *mut RemoveMutator_RemoveElement_Lambda,
    __args_2: *mut Node,
) -> bool {
    RemoveMutator_RemoveElement_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_d61b7(
    __args: *mut ProbingMutator_Mutate_Lambda_197,
    __args_2: *mut Node,
) -> bool {
    ProbingMutator_Mutate_Lambda_197::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d9ee(
    __args: *mut ProbingMutator_Mutate_Lambda_250,
    __args_2: *const pair<Builder_Slot, *mut Statement>,
    __args_3: *mut pair<Builder_Slot, *mut Statement>,
) -> bool {
    ProbingMutator_Mutate_Lambda_250::call_d3ce(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a59d(
    __args: *mut ProbingMutator_Mutate_Lambda_250,
    __args_2: *mut pair<Builder_Slot, *mut Statement>,
    __args_3: *const pair<Builder_Slot, *mut Statement>,
) -> bool {
    ProbingMutator_Mutate_Lambda_250::call_d3ce(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_08ac6(
    __args: *mut __all_of_4965_Lambda,
    __args_2: i8,
) -> bool {
    __all_of_4965_Lambda::__Cr_call_i8_ref_const_90f59(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_c55db(
    __args: *mut __find_generic_const_string_ptr_7c73_Lambda,
    __args_2: *const basic_string<i8>,
) -> bool {
    __find_generic_const_string_ptr_7c73_Lambda::__Cr_call_string_ref_string_ref_const_55_64b3f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_view_ref(
    __args: *mut __find_generic_6c43_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
) -> bool {
    __find_generic_6c43_Lambda::call_string_view_ref_string_view_ref_const_55(__args, __args_2)
}

impl __invoke_void_return_wrapper<bool> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_5e303(
        __args: *mut Run_Lambda_254,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_4e053(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_74adf(
        __args: *mut Run_Lambda_265,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_92eba(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_dea10(
        __args: *mut Run_Lambda_282,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_2b1dd(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_1649e(
        __args: *mut Run_Lambda_290,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ffe11(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_4c284(
        __args: *mut RunCoverageCounterChecks_Lambda_897,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_2be32(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_341_35201(
        __args: *mut CheckAdaptiveWindow_Lambda_556,
        __args_2: *const FakeComponent,
    ) -> bool {
        __Cr___invoke_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_88_b7b85(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_341_c4b17(
        __args: *mut CheckAdaptiveWindow_Lambda_563,
        __args_2: *const FakeComponent,
    ) -> bool {
        __Cr___invoke_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_88_1922e(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_19e9a(
        __args: *mut Shell_Reduce_Lambda_1002,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_80e97(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_60d86(
        __args: *mut Shell_Reduce_Lambda_1016,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b4d7(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_ed2c9(
        __args: *mut Shell_Reduce_Lambda_1027,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_78af2(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_e45d2(
        __args: *mut Shell_Reduce_Lambda_992,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_da1bf(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Program_ref_Lambda_ref_Program_ref_341_dcbd9(
        __args: *mut Selector_PickRelated_Lambda<Program, *const Program>,
        __args_2: *const Program,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Program_ref_Lambda_ref_Program_ref_88_e531b(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Program_ref_Lambda_ref_Program_ref_341_f5419(
        __args: *mut Corpus_Pick_Lambda,
        __args_2: *const Program,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Program_ref_Lambda_ref_Program_ref_88_777ea(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Program_ref_Lambda_ref_Program_ref_341_6d942(
        __args: *mut Corpus_PickPartner_Lambda,
        __args_2: *const Program,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Program_ref_Lambda_ref_Program_ref_88_1ef0b(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_0348b(
        __args: *mut Worker_Commit_Lambda_1073,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_1339a(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_03146(__args: *mut Worker_ProcessCrash_Lambda_1600) -> bool {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ebd76(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_9e1f7(
        __args: *mut Worker_ProcessCrash_Lambda_1625,
        __args_2: *const basic_string<i8>,
    ) -> bool {
        __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_5b5fe(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_341_0fb1a(
        __args: *mut GeneratorSet_Pick_Lambda,
        __args_2: *const Generator,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_88_9dea8(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_033bf(
        __args: *mut RuntimeAssistedMutator_FindProbe_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_f2800(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_341_8fe1a(
        __args: *mut InsertMutator_PickGenerator_Lambda,
        __args_2: *const Generator,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_88_c9251(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_c0d30(
        __args: *mut ExpressionMutator_MutateAccessor_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_8fee8(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_80ed7(
        __args: *mut CallMutator_Mutate_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_5cc21(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_17120(
        __args: *mut SpliceMutator_Mutate_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_d7e1f(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Mutator_ref(__args: *mut MutatorSet_Pick_Lambda, __args_2: *const Mutator) -> bool {
        __invoke_Lambda_ref_Mutator_ref(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_aa52a(
        __args: *mut OperationMutator_Mutate_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_6b732(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_8d31a(
        __args: *mut InputMutator_Mutate_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_822b4(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_f64a7(
        __args: *mut RemoveMutator_RemoveElement_Lambda,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_1c8e2(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_ac3d7(
        __args: *mut ProbingMutator_Mutate_Lambda_197,
        __args_2: *mut Node,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_d61b7(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<__Cr_vector_Expression_ptr_1a37f> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_60515(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        __args: *mut GenJitOptimize_Lambda_2037,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_694ba(ret, __args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d8bfb(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        __args: *mut GenLazyDeopt_Lambda_2598,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d1338(ret, __args);
    }
}

impl __invoke_void_return_wrapper<vector_string> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_14616(
        ret: *mut vector_string,
        __args: *mut RunSelftest_Lambda_1274,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d6d04(ret, __args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8e60d(
        ret: *mut vector_string,
        __args: *mut Worker_Start_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3f932(ret, __args);
    }
}

impl __invoke_void_return_wrapper<usize> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_771fd(__args: *mut CheckAdaptiveWindow_Lambda_541) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7039(__args)
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_11ee3(__args: *mut Worker_FuzzOne_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cddb9(__args);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_const_Scope_ptr_i32(
        __args: *mut ScopeAnalysis_Dump_Lambda,
        __args_2: *const Scope,
        __args_3: i32,
    ) {
        __invoke_Lambda_ref_const_Scope_ptr_i32(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4974(
        __args: *mut GeneratorSet_CreateDefault_Lambda,
        __args_2: *const i8,
        __args_3: *const i8,
        __args_4: f64,
        __args_5: u32,
        __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ) {
        __invoke_Lambda_ref_345f(__args, __args_2, __args_3, __args_4, __args_5, __args_6);
    }
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_4a074(
    __args: *mut Run_Lambda_254,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_5e303(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_b9ad9(
    __args: *mut Run_Lambda_265,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_74adf(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_21f6f(
    __args: *mut Run_Lambda_282,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_dea10(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_e17df(
    __args: *mut Run_Lambda_290,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_1649e(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a4cc4(
    __args: *mut RunCoverageCounterChecks_Lambda_897,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_4c284(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_853b(
    __args: *mut CheckAdaptiveWindow_Lambda_556,
    __args_2: *const FakeComponent,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_341_35201(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_0014(
    __args: *mut CheckAdaptiveWindow_Lambda_563,
    __args_2: *const FakeComponent,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_FakeComponent_ref_Lambda_ref_FakeComponent_ref_341_c4b17(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a78a9(
    __args: *mut Shell_Reduce_Lambda_1002,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_19e9a(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_1e7c1(
    __args: *mut Shell_Reduce_Lambda_1016,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_60d86(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_9c9c2(
    __args: *mut Shell_Reduce_Lambda_1027,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_ed2c9(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_70a33(
    __args: *mut Shell_Reduce_Lambda_992,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_e45d2(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_827c0(
    __args: *mut Selector_PickRelated_Lambda<Program, *const Program>,
    __args_2: *const Program,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Program_ref_Lambda_ref_Program_ref_341_dcbd9(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_5fadc(
    __args: *mut Corpus_Pick_Lambda,
    __args_2: *const Program,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Program_ref_Lambda_ref_Program_ref_341_f5419(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_896a2(
    __args: *mut Corpus_PickPartner_Lambda,
    __args_2: *const Program,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Program_ref_Lambda_ref_Program_ref_341_6d942(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_161ff(
    __args: *mut Worker_Commit_Lambda_1073,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_0348b(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref(__args: *mut Worker_ProcessCrash_Lambda_1600) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Lambda_ref_341_03146(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a2261(
    __args: *mut Worker_ProcessCrash_Lambda_1625,
    __args_2: *const basic_string<i8>,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_string_ref_Lambda_ref_string_ref_341_9e1f7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_e3dd3(
    __args: *mut GeneratorSet_Pick_Lambda,
    __args_2: *const Generator,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_341_0fb1a(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_53c9e(
    __args: *mut RuntimeAssistedMutator_FindProbe_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_033bf(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_996c9(
    __args: *mut InsertMutator_PickGenerator_Lambda,
    __args_2: *const Generator,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_341_8fe1a(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_8b19e(
    __args: *mut ExpressionMutator_MutateAccessor_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_c0d30(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_61696(
    __args: *mut CallMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_80ed7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_2e2c9(
    __args: *mut SpliceMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_17120(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_Mutator_ref(
    __args: *mut MutatorSet_Pick_Lambda,
    __args_2: *const Mutator,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_Mutator_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_ae74a(
    __args: *mut OperationMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_aa52a(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_18696(
    __args: *mut InputMutator_Mutate_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_8d31a(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_aef2a(
    __args: *mut RemoveMutator_RemoveElement_Lambda,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_f64a7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_91f87(
    __args: *mut ProbingMutator_Mutate_Lambda_197,
    __args_2: *mut Node,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_341_ac3d7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_b07fd(
    ret: *mut __Cr_vector_Expression_ptr_1a37f,
    __args: *mut GenJitOptimize_Lambda_2037,
) {
    __invoke_void_return_wrapper::<__Cr_vector_Expression_ptr_1a37f>::__Cr___call_Lambda_ref_Lambda_ref_341_60515(
        ret, __args,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_4f506(
    ret: *mut __Cr_vector_Expression_ptr_1a37f,
    __args: *mut GenLazyDeopt_Lambda_2598,
) {
    __invoke_void_return_wrapper::<__Cr_vector_Expression_ptr_1a37f>::__Cr___call_Lambda_ref_Lambda_ref_341_d8bfb(
        ret, __args,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_vector_string_Lambda_ref_Lambda_ref_355_f48c9(
    ret: *mut vector_string,
    __args: *mut RunSelftest_Lambda_1274,
) {
    __invoke_void_return_wrapper::<vector_string>::__Cr___call_Lambda_ref_Lambda_ref_341_14616(ret, __args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_vector_string_Lambda_ref_Lambda_ref_355_f8825(
    ret: *mut vector_string,
    __args: *mut Worker_Start_Lambda,
) {
    __invoke_void_return_wrapper::<vector_string>::__Cr___call_Lambda_ref_Lambda_ref_341_8e60d(ret, __args);
}

#[inline]
pub unsafe fn __invoke_r_usize_Lambda_ref(__args: *mut CheckAdaptiveWindow_Lambda_541) -> usize {
    __invoke_void_return_wrapper::<usize>::__Cr___call_Lambda_ref_Lambda_ref_341_771fd(__args)
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref(__args: *mut Worker_FuzzOne_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_11ee3(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a9f3(
    __args: *mut ScopeAnalysis_Dump_Lambda,
    __args_2: *const Scope,
    __args_3: i32,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_const_Scope_ptr_i32(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fced(
    __args: *mut GeneratorSet_CreateDefault_Lambda,
    __args_2: *const i8,
    __args_3: *const i8,
    __args_4: f64,
    __args_5: u32,
    __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4974(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6,
    );
}
