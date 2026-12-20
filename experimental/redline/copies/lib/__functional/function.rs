// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::experimental::redline::commands::minimize_command::{
    Run_Lambda_254, Run_Lambda_265, Run_Lambda_282, Run_Lambda_290,
};
use crate::experimental::redline::commands::selftest_command::{
    RunCoverageCounterChecks_Lambda_897, RunSelftest_Lambda_1274,
};
use crate::experimental::redline::commands::selftest_selection::{
    CheckAdaptiveWindow_Lambda_541, CheckAdaptiveWindow_Lambda_556, CheckAdaptiveWindow_Lambda_563, FakeComponent,
};
use crate::experimental::redline::commands::shell_command::{
    Shell_Reduce_Lambda_1002, Shell_Reduce_Lambda_1016, Shell_Reduce_Lambda_1027, Shell_Reduce_Lambda_992,
};
use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_996c9,
    __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_b7568,
    __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_e3dd3,
    __Cr___invoke_r_bool_Lambda_ref_Mutator_ref_Lambda_ref_Mutator_ref_355_618f6,
    __Cr___invoke_r_bool_Lambda_ref_Mutator_ref_Lambda_ref_Mutator_ref_355_98075,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_18696,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_2e2c9,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_53c9e,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_61696,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_8b19e,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_91f87,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_ae74a,
    __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_aef2a,
    __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_5fadc,
    __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_827c0,
    __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_896a2,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_161ff,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_1e7c1,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_21f6f,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_4a074,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_70a33,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_9c9c2,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a2261,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a4cc4,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a78a9,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_b9ad9,
    __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_e17df,
    __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_4f506,
    __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_b07fd,
    __Cr___invoke_r_vector_string_Lambda_ref_Lambda_ref_355_f48c9,
    __Cr___invoke_r_vector_string_Lambda_ref_Lambda_ref_355_f8825, __invoke_r_bool_Lambda_ref,
    __invoke_r_bool_Lambda_ref_0014, __invoke_r_bool_Lambda_ref_623d, __invoke_r_bool_Lambda_ref_853b,
    __invoke_r_usize_Lambda_ref, __invoke_r_void_Lambda_ref, __invoke_r_void_Lambda_ref_a9f3,
    __invoke_r_void_Lambda_ref_fced,
};
use crate::experimental::redline::copies::lib::__utility::swap::{
    __Cr_swap_fn_fn_ref_fn_ref_41_0a4c2, __Cr_swap_fn_fn_ref_fn_ref_41_3e8c0, __Cr_swap_fn_fn_ref_fn_ref_41_430a9,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Expression_ptr, vector_Statement_ptr};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::{
    Selector_FakeComponent_PickRelated_Lambda, Selector_Generator_PickRelated_Lambda,
    Selector_Mutator_PickRelated_Lambda, Selector_const_Program_PickRelated_Lambda,
};
use crate::experimental::redline::corpus::corpus::{Corpus_PickPartner_Lambda, Corpus_Pick_Lambda};
use crate::experimental::redline::engine::fuzzer::{
    Worker_Commit_Lambda_1073, Worker_FuzzOne_Lambda, Worker_ProcessCrash_Lambda_1600, Worker_ProcessCrash_Lambda_1625,
    Worker_Start_Lambda,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Scope, ScopeAnalysis_Dump_Lambda};
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{
    GenJitOptimize_Lambda_2037, GenLazyDeopt_Lambda_2598, GeneratorSet_CreateDefault_Lambda, GeneratorSet_Pick_Lambda,
};
use crate::experimental::redline::mutators::explore::RuntimeAssistedMutator_FindProbe_Lambda;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::mutators::{
    CallMutator_Mutate_Lambda, ExpressionMutator_MutateAccessor_Lambda, InputMutator_Mutate_Lambda,
    InsertMutator_PickGenerator_Lambda, MutatorSet_Pick_Lambda, OperationMutator_Mutate_Lambda,
    RemoveMutator_RemoveElement_Lambda, SpliceMutator_Mutate_Lambda,
};
use crate::experimental::redline::mutators::probing::ProbingMutator_Mutate_Lambda_197;
use crate::lib::__functional::function::{
    __Cr___throw_bad_function_call_d0da3, __Cr_function_fn_d0930, __function___policy_func_fn_0d5fa, __policy,
    __policy_storage,
};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::typeinfo::type_info;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_44e11, __Cr_function_fn_53e4b, __Cr_function_fn_d717d, __function___policy_func_fn_21674,
    __function___policy_func_fn_54a6b, __function___policy_func_fn_ba50e,
};
use crate::src::copies::lib::__utility::swap::{swap___policy_storage, swap_const___policy_ptr};

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_a49ce(p1: *const Run_Lambda_254) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_127e8(p1: *const Run_Lambda_265) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_1d5cb(p1: *const Run_Lambda_282) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f4921(p1: *const Run_Lambda_290) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_70b9a(p1: *const RunSelftest_Lambda_1274) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_352c2(p1: *const RunCoverageCounterChecks_Lambda_897) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_ee048(p1: *const CheckAdaptiveWindow_Lambda_541) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_a10f3(p1: *const CheckAdaptiveWindow_Lambda_556) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_fe582(p1: *const CheckAdaptiveWindow_Lambda_563) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_1b912(p1: *const Shell_Reduce_Lambda_1002) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_a0a72(p1: *const Shell_Reduce_Lambda_1016) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_05372(p1: *const Shell_Reduce_Lambda_1027) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e7e35(p1: *const Shell_Reduce_Lambda_992) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_d4951(
    p1: *const Selector_FakeComponent_PickRelated_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_8794a(p1: *const Selector_Mutator_PickRelated_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_70150(
    p1: *const Selector_Generator_PickRelated_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_456e0(
    p1: *const Selector_const_Program_PickRelated_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_b55ee(p1: *const Corpus_Pick_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_45739(p1: *const Corpus_PickPartner_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f535e(p1: *const Worker_Commit_Lambda_1073) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_50591(p1: *const Worker_Start_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f033a(p1: *const Worker_ProcessCrash_Lambda_1600) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_727a1(p1: *const Worker_ProcessCrash_Lambda_1625) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_388ae(p1: *const Worker_FuzzOne_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_ac0df(p1: *const ScopeAnalysis_Dump_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_75c8a(p1: *const GenJitOptimize_Lambda_2037) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_c3a64(p1: *const GenLazyDeopt_Lambda_2598) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_69a88(p1: *const GeneratorSet_CreateDefault_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_987e2(p1: *const GeneratorSet_Pick_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_bf439(
    p1: *const RuntimeAssistedMutator_FindProbe_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_71fbc(p1: *const InsertMutator_PickGenerator_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_cf472(
    p1: *const ExpressionMutator_MutateAccessor_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_37b89(p1: *const CallMutator_Mutate_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_0bb5d(p1: *const SpliceMutator_Mutate_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e804f(p1: *const MutatorSet_Pick_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_dd1ef(p1: *const OperationMutator_Mutate_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_06046(p1: *const InputMutator_Mutate_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_9225a(p1: *const RemoveMutator_RemoveElement_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e6b4c(p1: *const ProbingMutator_Mutate_Lambda_197) -> bool {
    false
}

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_82104 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_131e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_74444 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_6542a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_285d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_eac6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_02ef3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_3c6e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_20688 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_69bbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8f266 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_6d4f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_6fda7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_19fb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_3af7b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f1bd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_da984 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_955ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a7a5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c07fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a0695 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_adbde {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_974fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_24e3f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c006b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_0810d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_ec832 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_91013 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_5621b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f1962 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_ee071 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c2aa9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_fb112 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_0ed13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_5d062 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_2358f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_90cd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_05e04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_81867 {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_b6072() -> *const Self {
        __function___policy___create_Lambda___policy_381_345c9.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_89c1b() -> *const Self {
        __function___policy___create_Lambda___policy_369_6fb95.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f7b7d() -> *const Self {
        __function___policy___create_Lambda___policy_381_ed076.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c2f0b() -> *const Self {
        __function___policy___create_Lambda___policy_381_c18fe.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9d904() -> *const Self {
        __function___policy___create_Lambda___policy_369_5b771.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c59cb() -> *const Self {
        __function___policy___create_Lambda___policy_369_3d1fe.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_4f131() -> *const Self {
        __function___policy___create_Lambda___policy_369_6e95e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_936ad() -> *const Self {
        __function___policy___create_Lambda___policy_369_8a3ff.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3dba4() -> *const Self {
        __function___policy___create_Lambda___policy_369_b7286.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0f077() -> *const Self {
        __function___policy___create_Lambda___policy_381_d92af.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_16ed6() -> *const Self {
        __function___policy___create_Lambda___policy_381_7ff5e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5f5c4() -> *const Self {
        __function___policy___create_Lambda___policy_369_78f88.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0701d() -> *const Self {
        __function___policy___create_Lambda___policy_381_58249.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0a5b8() -> *const Self {
        __function___policy___create_Lambda___policy_381_9ac6d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9a628() -> *const Self {
        __function___policy___create_Lambda___policy_381_4da5e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_fab13() -> *const Self {
        __function___policy___create_Lambda___policy_381_470aa.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d714a() -> *const Self {
        __function___policy___create_Lambda___policy_381_79afd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8ca71() -> *const Self {
        __function___policy___create_Lambda___policy_369_cdffb.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_37e2f() -> *const Self {
        __function___policy___create_Lambda___policy_369_c9226.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c4936() -> *const Self {
        __function___policy___create_Lambda___policy_381_9654c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_332c7() -> *const Self {
        __function___policy___create_Lambda___policy_369_eb353.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7da23() -> *const Self {
        __function___policy___create_Lambda___policy_369_4c9ff.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_dbbd9() -> *const Self {
        __function___policy___create_Lambda___policy_381_d5b9d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3c03f() -> *const Self {
        __function___policy___create_Lambda___policy_381_6ecde.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_a1b7f() -> *const Self {
        __function___policy___create_Lambda___policy_369_79512.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_df6dd() -> *const Self {
        __function___policy___create_Lambda___policy_381_703e1.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_71323() -> *const Self {
        __function___policy___create_Lambda___policy_369_8a448.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_97480() -> *const Self {
        __function___policy___create_Lambda___policy_369_072c2.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_71d74() -> *const Self {
        __function___policy___create_Lambda___policy_369_90b8a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_1acb1() -> *const Self {
        __function___policy___create_Lambda___policy_369_4a16a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9f7ab() -> *const Self {
        __function___policy___create_Lambda___policy_369_21b8d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3ddbc() -> *const Self {
        __function___policy___create_Lambda___policy_369_6ff74.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_eeed9() -> *const Self {
        __function___policy___create_Lambda___policy_369_911d4.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_670e3() -> *const Self {
        __function___policy___create_Lambda___policy_369_20da4.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_4a7ff() -> *const Self {
        __function___policy___create_Lambda___policy_369_087f6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e5d3e() -> *const Self {
        __function___policy___create_Lambda___policy_369_11969.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_65176() -> *const Self {
        __function___policy___create_Lambda___policy_381_274d5.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9f84b() -> *const Self {
        __function___policy___create_Lambda___policy_369_3fe90.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_559dc() -> *const Self {
        __function___policy___create_Lambda___policy_369_63e52.p()
    }
}

pub static __function___policy___create_Lambda___policy_369_6e95e: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_8a3ff: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_3fe90: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_21b8d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_20da4: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_90b8a: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_6ff74: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_11969: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_3d1fe: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_63e52: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_cdffb: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_4a16a: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_911d4: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_4c9ff: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_eb353: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_c9226: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_78f88: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_087f6: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_8a448: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_b7286: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_072c2: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_79512: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_6fb95: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_5b771: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_381_ed076: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_8111f),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_60d38),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_79afd: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_81ff2),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_c1163),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_345c9: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_1d6b4),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3eb5a),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_9654c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e06b6),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_d915e),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_703e1: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e992b),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_b3202),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_274d5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_c1fbd),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_77464),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_7ff5e: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_6fc8a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_5001d),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d5b9d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_7b004),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_1b3e2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_9ac6d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_c19f5),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_181cc),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_58249: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_c0540),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_9e508),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_470aa: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_f262a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_43e19),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_4da5e: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_6c26d),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_efb3b),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_6ecde: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_952ae),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_7b96f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d92af: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_f7486),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_1a26f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_c18fe: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_f73ff),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_6a84a),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_8d62a(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Run_Lambda_254;
        rt::new_at(rt::operator_new(size_of::<Run_Lambda_254>()) as *mut Run_Lambda_254, *f) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_1d6b4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_8d62a(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_d3f59(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Run_Lambda_282;
        let p_1 = rt::operator_new(size_of::<Run_Lambda_282>()) as *mut Run_Lambda_282;
        Run_Lambda_282::local_ctor_Lambda_ref_ff48b(p_1, f);
        p_1 as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_8111f(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_d3f59(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_7aaf7(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Run_Lambda_290;
        rt::new_at(rt::operator_new(size_of::<Run_Lambda_290>()) as *mut Run_Lambda_290, *f) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f73ff(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_7aaf7(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_d45f8(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Shell_Reduce_Lambda_1002;
        let p_1 = rt::operator_new(size_of::<Shell_Reduce_Lambda_1002>()) as *mut Shell_Reduce_Lambda_1002;
        Shell_Reduce_Lambda_1002::local_ctor_Lambda_ref_494a0(p_1, f);
        p_1 as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f7486(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_d45f8(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_350ed(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Shell_Reduce_Lambda_1016;
        let p_1 = rt::operator_new(size_of::<Shell_Reduce_Lambda_1016>()) as *mut Shell_Reduce_Lambda_1016;
        Shell_Reduce_Lambda_1016::local_ctor_Lambda_ref_887df(p_1, f);
        p_1 as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_6fc8a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_350ed(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_f4ebc(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Shell_Reduce_Lambda_992;
        rt::new_at(rt::operator_new(size_of::<Shell_Reduce_Lambda_992>()) as *mut Shell_Reduce_Lambda_992, *f)
            as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c0540(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_f4ebc(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_ceae1(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Selector_FakeComponent_PickRelated_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<Selector_FakeComponent_PickRelated_Lambda>())
                as *mut Selector_FakeComponent_PickRelated_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_65990(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Selector_Mutator_PickRelated_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<Selector_Mutator_PickRelated_Lambda>())
                as *mut Selector_Mutator_PickRelated_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_2fb09(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Selector_Generator_PickRelated_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<Selector_Generator_PickRelated_Lambda>())
                as *mut Selector_Generator_PickRelated_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_987f9(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Selector_const_Program_PickRelated_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<Selector_const_Program_PickRelated_Lambda>())
                as *mut Selector_const_Program_PickRelated_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c19f5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_2fb09(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_6c26d(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_ceae1(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f262a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_65990(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_81ff2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_987f9(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_f5ad8(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Worker_Commit_Lambda_1073;
        rt::new_at(rt::operator_new(size_of::<Worker_Commit_Lambda_1073>()) as *mut Worker_Commit_Lambda_1073, *f)
            as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e06b6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_f5ad8(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_443f0(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Worker_ProcessCrash_Lambda_1625;
        rt::new_at(
            rt::operator_new(size_of::<Worker_ProcessCrash_Lambda_1625>()) as *mut Worker_ProcessCrash_Lambda_1625,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_7b004(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_443f0(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_3adad(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const Worker_FuzzOne_Lambda;
        rt::new_at(rt::operator_new(size_of::<Worker_FuzzOne_Lambda>()) as *mut Worker_FuzzOne_Lambda, *f)
            as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_952ae(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_3adad(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_bd1af(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const GenJitOptimize_Lambda_2037;
        rt::new_at(rt::operator_new(size_of::<GenJitOptimize_Lambda_2037>()) as *mut GenJitOptimize_Lambda_2037, *f)
            as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e992b(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_bd1af(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_d65c1(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const InputMutator_Mutate_Lambda;
        rt::new_at(rt::operator_new(size_of::<InputMutator_Mutate_Lambda>()) as *mut InputMutator_Mutate_Lambda, *f)
            as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c1fbd(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_d65c1(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_027e2(__s: *mut rt::c_void) {
        if !(__s as *mut Run_Lambda_254).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3eb5a(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_027e2(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_e5e07(__s: *mut rt::c_void) {
        if !(__s as *mut Run_Lambda_282).is_null() {
            Run_Lambda_282::dtor(__s as *mut Run_Lambda_282);
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_60d38(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_e5e07(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_a0ce3(__s: *mut rt::c_void) {
        if !(__s as *mut Run_Lambda_290).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_6a84a(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_a0ce3(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_ac381(__s: *mut rt::c_void) {
        if !(__s as *mut Shell_Reduce_Lambda_1002).is_null() {
            Shell_Reduce_Lambda_1002::dtor(__s as *mut Shell_Reduce_Lambda_1002);
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_1a26f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_ac381(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_156b9(__s: *mut rt::c_void) {
        if !(__s as *mut Shell_Reduce_Lambda_1016).is_null() {
            Shell_Reduce_Lambda_1016::dtor(__s as *mut Shell_Reduce_Lambda_1016);
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_5001d(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_156b9(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_5d1e6(__s: *mut rt::c_void) {
        if !(__s as *mut Shell_Reduce_Lambda_992).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_9e508(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_5d1e6(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_8c561(__s: *mut rt::c_void) {
        if !(__s as *mut Selector_FakeComponent_PickRelated_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_d28de(__s: *mut rt::c_void) {
        if !(__s as *mut Selector_Mutator_PickRelated_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_d17e2(__s: *mut rt::c_void) {
        if !(__s as *mut Selector_Generator_PickRelated_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_2987f(__s: *mut rt::c_void) {
        if !(__s as *mut Selector_const_Program_PickRelated_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_43e19(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_d28de(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_efb3b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_8c561(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_181cc(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_d17e2(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_c1163(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_2987f(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_ca9df(__s: *mut rt::c_void) {
        if !(__s as *mut Worker_Commit_Lambda_1073).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_d915e(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_ca9df(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_42354(__s: *mut rt::c_void) {
        if !(__s as *mut Worker_ProcessCrash_Lambda_1625).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_1b3e2(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_42354(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_68558(__s: *mut rt::c_void) {
        if !(__s as *mut Worker_FuzzOne_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_7b96f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_68558(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_6866e(__s: *mut rt::c_void) {
        if !(__s as *mut GenJitOptimize_Lambda_2037).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_b3202(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_6866e(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_40349(__s: *mut rt::c_void) {
        if !(__s as *mut InputMutator_Mutate_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_77464(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_40349(p0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_c2008 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const FakeComponent) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_9497b {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const Generator) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_384ba {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const Mutator) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_d20ba {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const Program) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_371f9 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const string) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_7ebc8 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Node) -> bool>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_5519b {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*mut vector_Expression_ptr, *const __policy_storage)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_8b079 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<
        unsafe fn(
            *const __policy_storage,
            *const i8,
            *const i8,
            f64,
            u32,
            Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector_Statement_ptr) -> bool>,
        ),
    >,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_07e39 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const Scope, i32)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage) -> bool { __Cr___throw_bad_function_call_d0da3() }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage, p2: *const string) -> bool {
        __Cr___throw_bad_function_call_d0da3()
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_337f7(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Worker_ProcessCrash_Lambda_1600;
        __invoke_r_bool_Lambda_ref(func)
    }
}

impl __function___policy_func_fn_c2008 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_6e248(
        __buf: *const __policy_storage,
        __args: *const FakeComponent,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindow_Lambda_556;
        __invoke_r_bool_Lambda_ref_853b(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_75a24(
        __buf: *const __policy_storage,
        __args: *const FakeComponent,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindow_Lambda_563;
        __invoke_r_bool_Lambda_ref_0014(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_95a3b(
        __buf: *const __policy_storage,
        __args: *const FakeComponent,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_FakeComponent_PickRelated_Lambda;
        __invoke_r_bool_Lambda_ref_623d(func, __args)
    }
}

impl __function___policy_func_fn_9497b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_8f549(
        __buf: *const __policy_storage,
        __args: *const Generator,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_Generator_PickRelated_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_b7568(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_f03b2(
        __buf: *const __policy_storage,
        __args: *const Generator,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GeneratorSet_Pick_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_e3dd3(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_923b6(
        __buf: *const __policy_storage,
        __args: *const Generator,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InsertMutator_PickGenerator_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_996c9(func, __args)
    }
}

impl __function___policy_func_fn_384ba {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_baf5f(
        __buf: *const __policy_storage,
        __args: *const Mutator,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_Mutator_PickRelated_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Mutator_ref_Lambda_ref_Mutator_ref_355_618f6(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_a1cdc(
        __buf: *const __policy_storage,
        __args: *const Mutator,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MutatorSet_Pick_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Mutator_ref_Lambda_ref_Mutator_ref_355_98075(func, __args)
    }
}

impl __function___policy_func_fn_d20ba {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Program_ref_450_41d94(
        __buf: *const __policy_storage,
        __args: *const Program,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_const_Program_PickRelated_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_827c0(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Program_ref_450_598e3(
        __buf: *const __policy_storage,
        __args: *const Program,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Corpus_Pick_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_5fadc(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Program_ref_450_f8f5f(
        __buf: *const __policy_storage,
        __args: *const Program,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Corpus_PickPartner_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Program_ref_Lambda_ref_Program_ref_355_896a2(func, __args)
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_d1934(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Run_Lambda_254;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_4a074(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_92ee3(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Run_Lambda_265;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_b9ad9(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_75f93(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Run_Lambda_282;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_21f6f(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_3092c(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Run_Lambda_290;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_e17df(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_cae00(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunCoverageCounterChecks_Lambda_897;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a4cc4(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_b7c50(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Shell_Reduce_Lambda_1002;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a78a9(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_0d9a8(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Shell_Reduce_Lambda_1016;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_1e7c1(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_95acc(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Shell_Reduce_Lambda_1027;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_9c9c2(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_2681b(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Shell_Reduce_Lambda_992;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_70a33(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_716ca(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Worker_Commit_Lambda_1073;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_161ff(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_ref_450_d2e05(
        __buf: *const __policy_storage,
        __args: *const string,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Worker_ProcessCrash_Lambda_1625;
        __Cr___invoke_r_bool_Lambda_ref_string_ref_Lambda_ref_string_ref_355_a2261(func, __args)
    }
}

impl __function___policy_func_fn_7ebc8 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_5a498(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RuntimeAssistedMutator_FindProbe_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_53c9e(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_c7be1(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ExpressionMutator_MutateAccessor_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_8b19e(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_dc341(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallMutator_Mutate_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_61696(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_2fd8b(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SpliceMutator_Mutate_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_2e2c9(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_0ccf3(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut OperationMutator_Mutate_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_ae74a(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_ea992(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = *(*__buf).__large() as *mut InputMutator_Mutate_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_18696(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_af24c(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RemoveMutator_RemoveElement_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_aef2a(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_85a36(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ProbingMutator_Mutate_Lambda_197;
        __Cr___invoke_r_bool_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_91f87(func, __args)
    }
}

impl __function___policy_func_fn_5519b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ce8f6(
        ret: *mut vector_Expression_ptr,
        __buf: *const __policy_storage,
    ) {
        let func = *(*__buf).__large() as *mut GenJitOptimize_Lambda_2037;
        __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_b07fd(ret, func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ca6ad(
        ret: *mut vector_Expression_ptr,
        __buf: *const __policy_storage,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenLazyDeopt_Lambda_2598;
        __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_4f506(ret, func);
    }
}

impl __function___policy_func_fn_ba50e {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_07412(
        ret: *mut vector_string,
        __buf: *const __policy_storage,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RunSelftest_Lambda_1274;
        __Cr___invoke_r_vector_string_Lambda_ref_Lambda_ref_355_f48c9(ret, func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ad2df(
        ret: *mut vector_string,
        __buf: *const __policy_storage,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Worker_Start_Lambda;
        __Cr___invoke_r_vector_string_Lambda_ref_Lambda_ref_355_f8825(ret, func);
    }
}

impl __function___policy_func_fn_54a6b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_51a24(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindow_Lambda_541;
        __invoke_r_usize_Lambda_ref(func)
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d998d(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut Worker_FuzzOne_Lambda;
        __invoke_r_void_Lambda_ref(func);
    }
}

impl __function___policy_func_fn_8b079 {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *const i8,
        __args_3: *const i8,
        __args_4: f64,
        __args_5: u32,
        __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector_Statement_ptr) -> bool>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GeneratorSet_CreateDefault_Lambda;
        __invoke_r_void_Lambda_ref_fced(func, __args, __args_3, __args_4, __args_5, __args_6);
    }
}

impl __function___policy_func_fn_07e39 {
    #[inline]
    pub unsafe fn __call_func_Lambda(__buf: *const __policy_storage, __args: *const Scope, __args_3: i32) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeAnalysis_Dump_Lambda;
        __invoke_r_void_Lambda_ref_a9f3(func, __args, __args_3);
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_28b62(
        this: *mut Self,
        __f: *mut Worker_ProcessCrash_Lambda_1600,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f033a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_337f7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7da23();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_adbde)
            as *mut __function___use_small_storage_Lambda_adbde as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_ProcessCrash_Lambda_1600, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Worker_ProcessCrash_Lambda_1600>()) as *mut Worker_ProcessCrash_Lambda_1600,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_c2008 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d616d(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindow_Lambda_556,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_a10f3(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_6e248);
        (*this).__policy_ = __policy::__function___create_Lambda_367_936ad();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_3c6e5)
            as *mut __function___use_small_storage_Lambda_3c6e5 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut CheckAdaptiveWindow_Lambda_556;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CheckAdaptiveWindow_Lambda_556>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a2d44(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindow_Lambda_563,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_fe582(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_75a24);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3dba4();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_20688)
            as *mut __function___use_small_storage_Lambda_20688 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut CheckAdaptiveWindow_Lambda_563;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CheckAdaptiveWindow_Lambda_563>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_25c5b(
        this: *mut Self,
        __f: *mut Selector_FakeComponent_PickRelated_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_d4951(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_95a3b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9a628();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_3af7b)
            as *mut __function___use_small_storage_Lambda_3af7b as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Selector_FakeComponent_PickRelated_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_FakeComponent_PickRelated_Lambda>())
                    as *mut Selector_FakeComponent_PickRelated_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_9497b {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7ee12(
        this: *mut Self,
        __f: *mut Selector_Generator_PickRelated_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_70150(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_8f549);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0a5b8();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_19fb2)
            as *mut __function___use_small_storage_Lambda_19fb2 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Selector_Generator_PickRelated_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_Generator_PickRelated_Lambda>())
                    as *mut Selector_Generator_PickRelated_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_110eb(this: *mut Self, __f: *mut GeneratorSet_Pick_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_987e2(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_f03b2);
        (*this).__policy_ = __policy::__function___create_Lambda_367_71d74();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_5621b)
            as *mut __function___use_small_storage_Lambda_5621b as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GeneratorSet_Pick_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GeneratorSet_Pick_Lambda>()) as *mut GeneratorSet_Pick_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2fb3b(
        this: *mut Self,
        __f: *mut InsertMutator_PickGenerator_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_71fbc(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_923b6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9f7ab();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_ee071)
            as *mut __function___use_small_storage_Lambda_ee071 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut InsertMutator_PickGenerator_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<InsertMutator_PickGenerator_Lambda>())
                    as *mut InsertMutator_PickGenerator_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_384ba {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7318e(
        this: *mut Self,
        __f: *mut Selector_Mutator_PickRelated_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_8794a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_baf5f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fab13();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f1bd6)
            as *mut __function___use_small_storage_Lambda_f1bd6 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Selector_Mutator_PickRelated_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_Mutator_PickRelated_Lambda>())
                    as *mut Selector_Mutator_PickRelated_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dea03(this: *mut Self, __f: *mut MutatorSet_Pick_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_e804f(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_a1cdc);
        (*this).__policy_ = __policy::__function___create_Lambda_367_4a7ff();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_5d062)
            as *mut __function___use_small_storage_Lambda_5d062 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MutatorSet_Pick_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<MutatorSet_Pick_Lambda>()) as *mut MutatorSet_Pick_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_d20ba {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b3d1e(
        this: *mut Self,
        __f: *mut Selector_const_Program_PickRelated_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_456e0(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Program_ref_450_41d94);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d714a();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_da984)
            as *mut __function___use_small_storage_Lambda_da984 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Selector_const_Program_PickRelated_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_const_Program_PickRelated_Lambda>())
                    as *mut Selector_const_Program_PickRelated_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_21a3e(this: *mut Self, __f: *mut Corpus_Pick_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_b55ee(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Program_ref_450_598e3);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8ca71();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_955ab)
            as *mut __function___use_small_storage_Lambda_955ab as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut Corpus_Pick_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Corpus_Pick_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a8a4c(this: *mut Self, __f: *mut Corpus_PickPartner_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_45739(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Program_ref_450_f8f5f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_37e2f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a7a5c)
            as *mut __function___use_small_storage_Lambda_a7a5c as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut Corpus_PickPartner_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Corpus_PickPartner_Lambda>());
        }
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_df58d(this: *mut Self, __f: *mut Run_Lambda_254) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_a49ce(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_d1934);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b6072();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_82104)
            as *mut __function___use_small_storage_Lambda_82104 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Run_Lambda_254, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<Run_Lambda_254>()) as *mut Run_Lambda_254, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_62748(this: *mut Self, __f: *mut Run_Lambda_265) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_127e8(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_92ee3);
        (*this).__policy_ = __policy::__function___create_Lambda_367_89c1b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_131e3)
            as *mut __function___use_small_storage_Lambda_131e3 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Run_Lambda_265, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<Run_Lambda_265>()) as *mut Run_Lambda_265, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_20be0(this: *mut Self, __f: *mut Run_Lambda_282) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_1d5cb(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_75f93);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f7b7d();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_74444)
            as *mut __function___use_small_storage_Lambda_74444 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            let p_1 = &raw mut (*this).__buf_.__small as *mut Run_Lambda_282;
            Run_Lambda_282::local_ctor_Lambda_ref_0a12d(p_1, __f);
            p_1;
        } else {
            let p_2 = rt::operator_new(size_of::<Run_Lambda_282>()) as *mut Run_Lambda_282;
            Run_Lambda_282::local_ctor_Lambda_ref_0a12d(p_2, __f);
            *(*this).__buf_.__large() = p_2 as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a53f5(this: *mut Self, __f: *mut Run_Lambda_290) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f4921(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_3092c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c2f0b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_6542a)
            as *mut __function___use_small_storage_Lambda_6542a as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Run_Lambda_290, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<Run_Lambda_290>()) as *mut Run_Lambda_290, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4cdfa(
        this: *mut Self,
        __f: *mut RunCoverageCounterChecks_Lambda_897,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_352c2(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_cae00);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c59cb();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_eac6d)
            as *mut __function___use_small_storage_Lambda_eac6d as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut RunCoverageCounterChecks_Lambda_897;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<RunCoverageCounterChecks_Lambda_897>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d3f88(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1002) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_1b912(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_b7c50);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0f077();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_69bbf)
            as *mut __function___use_small_storage_Lambda_69bbf as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            let p_1 = &raw mut (*this).__buf_.__small as *mut Shell_Reduce_Lambda_1002;
            Shell_Reduce_Lambda_1002::local_ctor_Lambda_ref_abe1b(p_1, __f);
            p_1;
        } else {
            let p_2 = rt::operator_new(size_of::<Shell_Reduce_Lambda_1002>()) as *mut Shell_Reduce_Lambda_1002;
            Shell_Reduce_Lambda_1002::local_ctor_Lambda_ref_abe1b(p_2, __f);
            *(*this).__buf_.__large() = p_2 as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_239f3(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1016) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_a0a72(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_0d9a8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_16ed6();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8f266)
            as *mut __function___use_small_storage_Lambda_8f266 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            let p_1 = &raw mut (*this).__buf_.__small as *mut Shell_Reduce_Lambda_1016;
            Shell_Reduce_Lambda_1016::local_ctor_Lambda_ref_dafdb(p_1, __f);
            p_1;
        } else {
            let p_2 = rt::operator_new(size_of::<Shell_Reduce_Lambda_1016>()) as *mut Shell_Reduce_Lambda_1016;
            Shell_Reduce_Lambda_1016::local_ctor_Lambda_ref_dafdb(p_2, __f);
            *(*this).__buf_.__large() = p_2 as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_24e63(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1027) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_05372(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_95acc);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5f5c4();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_6d4f0)
            as *mut __function___use_small_storage_Lambda_6d4f0 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Shell_Reduce_Lambda_1027, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Shell_Reduce_Lambda_1027>()) as *mut Shell_Reduce_Lambda_1027,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ab646(this: *mut Self, __f: *mut Shell_Reduce_Lambda_992) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_e7e35(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_2681b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0701d();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_6fda7)
            as *mut __function___use_small_storage_Lambda_6fda7 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Shell_Reduce_Lambda_992, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Shell_Reduce_Lambda_992>()) as *mut Shell_Reduce_Lambda_992,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7e46d(this: *mut Self, __f: *mut Worker_Commit_Lambda_1073) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f535e(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_716ca);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c4936();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c07fb)
            as *mut __function___use_small_storage_Lambda_c07fb as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_Commit_Lambda_1073, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Worker_Commit_Lambda_1073>()) as *mut Worker_Commit_Lambda_1073,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_40e7a(
        this: *mut Self,
        __f: *mut Worker_ProcessCrash_Lambda_1625,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_727a1(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_d2e05);
        (*this).__policy_ = __policy::__function___create_Lambda_367_dbbd9();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_974fe)
            as *mut __function___use_small_storage_Lambda_974fe as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_ProcessCrash_Lambda_1625, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Worker_ProcessCrash_Lambda_1625>()) as *mut Worker_ProcessCrash_Lambda_1625,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_7ebc8 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7593c(
        this: *mut Self,
        __f: *mut RuntimeAssistedMutator_FindProbe_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_bf439(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_5a498);
        (*this).__policy_ = __policy::__function___create_Lambda_367_1acb1();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f1962)
            as *mut __function___use_small_storage_Lambda_f1962 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut RuntimeAssistedMutator_FindProbe_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<RuntimeAssistedMutator_FindProbe_Lambda>())
                    as *mut RuntimeAssistedMutator_FindProbe_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c3eab(
        this: *mut Self,
        __f: *mut ExpressionMutator_MutateAccessor_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_cf472(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_c7be1);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3ddbc();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c2aa9)
            as *mut __function___use_small_storage_Lambda_c2aa9 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ExpressionMutator_MutateAccessor_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ExpressionMutator_MutateAccessor_Lambda>())
                    as *mut ExpressionMutator_MutateAccessor_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b54c8(this: *mut Self, __f: *mut CallMutator_Mutate_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_37b89(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_dc341);
        (*this).__policy_ = __policy::__function___create_Lambda_367_eeed9();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_fb112)
            as *mut __function___use_small_storage_Lambda_fb112 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut CallMutator_Mutate_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CallMutator_Mutate_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_08f33(
        this: *mut Self,
        __f: *mut SpliceMutator_Mutate_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_0bb5d(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_2fd8b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_670e3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_0ed13)
            as *mut __function___use_small_storage_Lambda_0ed13 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut SpliceMutator_Mutate_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<SpliceMutator_Mutate_Lambda>()) as *mut SpliceMutator_Mutate_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_af919(
        this: *mut Self,
        __f: *mut OperationMutator_Mutate_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_dd1ef(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_0ccf3);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e5d3e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_2358f)
            as *mut __function___use_small_storage_Lambda_2358f as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut OperationMutator_Mutate_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<OperationMutator_Mutate_Lambda>()) as *mut OperationMutator_Mutate_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_027ed(this: *mut Self, __f: *mut InputMutator_Mutate_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_06046(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_ea992);
        (*this).__policy_ = __policy::__function___create_Lambda_367_65176();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_90cd4)
            as *mut __function___use_small_storage_Lambda_90cd4 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut InputMutator_Mutate_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<InputMutator_Mutate_Lambda>()) as *mut InputMutator_Mutate_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3062b(
        this: *mut Self,
        __f: *mut RemoveMutator_RemoveElement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_9225a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_af24c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9f84b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_05e04)
            as *mut __function___use_small_storage_Lambda_05e04 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut RemoveMutator_RemoveElement_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<RemoveMutator_RemoveElement_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c7247(
        this: *mut Self,
        __f: *mut ProbingMutator_Mutate_Lambda_197,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_e6b4c(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_85a36);
        (*this).__policy_ = __policy::__function___create_Lambda_367_559dc();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_81867)
            as *mut __function___use_small_storage_Lambda_81867 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ProbingMutator_Mutate_Lambda_197, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ProbingMutator_Mutate_Lambda_197>())
                    as *mut ProbingMutator_Mutate_Lambda_197,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_5519b {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_634e4(this: *mut Self, __f: *mut GenJitOptimize_Lambda_2037) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_75c8a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ce8f6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_df6dd();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_0810d)
            as *mut __function___use_small_storage_Lambda_0810d as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GenJitOptimize_Lambda_2037, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GenJitOptimize_Lambda_2037>()) as *mut GenJitOptimize_Lambda_2037,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_77154(this: *mut Self, __f: *mut GenLazyDeopt_Lambda_2598) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_c3a64(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ca6ad);
        (*this).__policy_ = __policy::__function___create_Lambda_367_71323();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_ec832)
            as *mut __function___use_small_storage_Lambda_ec832 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GenLazyDeopt_Lambda_2598, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GenLazyDeopt_Lambda_2598>()) as *mut GenLazyDeopt_Lambda_2598,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_ba50e {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5e3de(this: *mut Self, __f: *mut RunSelftest_Lambda_1274) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_70b9a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_07412);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9d904();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_285d2)
            as *mut __function___use_small_storage_Lambda_285d2 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut RunSelftest_Lambda_1274, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<RunSelftest_Lambda_1274>()) as *mut RunSelftest_Lambda_1274,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_98a7e(this: *mut Self, __f: *mut Worker_Start_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_50591(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ad2df);
        (*this).__policy_ = __policy::__function___create_Lambda_367_332c7();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a0695)
            as *mut __function___use_small_storage_Lambda_a0695 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_Start_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<Worker_Start_Lambda>()) as *mut Worker_Start_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_54a6b {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c404d(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindow_Lambda_541,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_ee048(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_51a24);
        (*this).__policy_ = __policy::__function___create_Lambda_367_4f131();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_02ef3)
            as *mut __function___use_small_storage_Lambda_02ef3 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CheckAdaptiveWindow_Lambda_541, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CheckAdaptiveWindow_Lambda_541>()) as *mut CheckAdaptiveWindow_Lambda_541,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_004b3(this: *mut Self, __f: *mut Worker_FuzzOne_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_388ae(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d998d);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3c03f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_24e3f)
            as *mut __function___use_small_storage_Lambda_24e3f as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_FuzzOne_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<Worker_FuzzOne_Lambda>()) as *mut Worker_FuzzOne_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_8b079 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut GeneratorSet_CreateDefault_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_69a88(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_97480();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_91013)
            as *mut __function___use_small_storage_Lambda_91013 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GeneratorSet_CreateDefault_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GeneratorSet_CreateDefault_Lambda>())
                    as *mut GeneratorSet_CreateDefault_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_07e39 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut ScopeAnalysis_Dump_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_ac0df(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_a1b7f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c006b)
            as *mut __function___use_small_storage_Lambda_c006b as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ScopeAnalysis_Dump_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeAnalysis_Dump_Lambda>()) as *mut ScopeAnalysis_Dump_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_5519b {
    #[inline]
    pub unsafe fn new(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }
}

impl __function___policy_func_fn_c2008 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9497b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_384ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d20ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_7ebc8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_5519b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_8b079 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_07e39 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ba50e {
    #[inline]
    pub unsafe fn op_assign___policy_func_fn_ref(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::op_assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }
}

impl __function___policy_func_fn_54a6b {
    #[inline]
    pub unsafe fn op_assign___policy_func_fn_ref(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::op_assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_c2008 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const FakeComponent) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_9497b {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Generator) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_384ba {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Mutator) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_d20ba {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Program) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const string) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_7ebc8 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Node) -> bool {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args)
    }
}

impl __function___policy_func_fn_5519b {
    #[inline]
    pub unsafe fn call(ret: *mut vector_Expression_ptr, this: *const Self) {
        rt::known((*this).__func_)(ret, &raw const (*this).__buf_);
    }
}

impl __function___policy_func_fn_8b079 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const i8,
        __args_2: *const i8,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector_Statement_ptr) -> bool>,
    ) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3, __args_4, __args_5);
    }
}

impl __function___policy_func_fn_07e39 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Scope, __args_2: i32) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2);
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __Cr_swap_fn_fn_ref_fn_ref_41_0a4c2(&raw mut (*this).__func_, &raw mut (*__f).__func_);
        swap_const___policy_ptr(&raw mut (*this).__policy_, &raw mut (*__f).__policy_);
        swap___policy_storage(&raw mut (*this).__buf_, &raw mut (*__f).__buf_);
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __Cr_swap_fn_fn_ref_fn_ref_41_3e8c0(&raw mut (*this).__func_, &raw mut (*__f).__func_);
        swap_const___policy_ptr(&raw mut (*this).__policy_, &raw mut (*__f).__policy_);
        swap___policy_storage(&raw mut (*this).__buf_, &raw mut (*__f).__buf_);
    }
}

impl __function___policy_func_fn_ba50e {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __Cr_swap_fn_fn_ref_fn_ref_41_430a9(&raw mut (*this).__func_, &raw mut (*__f).__func_);
        swap_const___policy_ptr(&raw mut (*this).__policy_, &raw mut (*__f).__policy_);
        swap___policy_storage(&raw mut (*this).__buf_, &raw mut (*__f).__buf_);
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_76416 {
    pub __f_: __function___policy_func_fn_c2008,
}

impl rt::Destroy for __Cr_function_fn_76416 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_76416) { __Cr_function_fn_76416::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_fcf10 {
    pub __f_: __function___policy_func_fn_9497b,
}

impl rt::Destroy for __Cr_function_fn_fcf10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_fcf10) { __Cr_function_fn_fcf10::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_46bab {
    pub __f_: __function___policy_func_fn_384ba,
}

impl rt::Destroy for __Cr_function_fn_46bab {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_46bab) { __Cr_function_fn_46bab::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_8027d {
    pub __f_: __function___policy_func_fn_d20ba,
}

impl rt::Destroy for __Cr_function_fn_8027d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_8027d) { __Cr_function_fn_8027d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_59488 {
    pub __f_: __function___policy_func_fn_371f9,
}

impl rt::Destroy for __Cr_function_fn_59488 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_59488) { __Cr_function_fn_59488::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_9df7b {
    pub __f_: __function___policy_func_fn_7ebc8,
}

impl rt::Destroy for __Cr_function_fn_9df7b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_9df7b) { __Cr_function_fn_9df7b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_78d48 {
    pub __f_: __function___policy_func_fn_5519b,
}

impl rt::Destroy for __Cr_function_fn_78d48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_78d48) { __Cr_function_fn_78d48::dtor(this) }
}

impl rt::Destroy for __Cr_function_fn_53e4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_53e4b) { __Cr_function_fn_53e4b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_69b7d {
    pub __f_: __function___policy_func_fn_8b079,
}

impl rt::Destroy for __Cr_function_fn_69b7d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_69b7d) { __Cr_function_fn_69b7d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_acf67 {
    pub __f_: __function___policy_func_fn_07e39,
}

impl rt::Destroy for __Cr_function_fn_acf67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_acf67) { __Cr_function_fn_acf67::dtor(this) }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_21674::new() } }
}

impl __Cr_function_fn_59488 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_371f9::new() } }
}

impl __Cr_function_fn_78d48 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_5519b::new(&raw mut (*p1).__f_) }
    }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_70687(this: *mut Self, mut __f: Worker_ProcessCrash_Lambda_1600) {
        __function___policy_func_fn_21674::__function_ctor_Lambda_0_Lambda_ref_460_28b62(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_76416 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8d3d5(this: *mut Self, mut __f: CheckAdaptiveWindow_Lambda_556) {
        __function___policy_func_fn_c2008::__function_ctor_Lambda_0_Lambda_ref_460_d616d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_68dbe(this: *mut Self, mut __f: CheckAdaptiveWindow_Lambda_563) {
        __function___policy_func_fn_c2008::__function_ctor_Lambda_0_Lambda_ref_460_a2d44(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d503e(
        this: *mut Self,
        mut __f: Selector_FakeComponent_PickRelated_Lambda,
    ) {
        __function___policy_func_fn_c2008::__function_ctor_Lambda_0_Lambda_ref_460_25c5b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_fcf10 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d69d4(
        this: *mut Self,
        mut __f: Selector_Generator_PickRelated_Lambda,
    ) {
        __function___policy_func_fn_9497b::__function_ctor_Lambda_0_Lambda_ref_460_7ee12(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8ce56(this: *mut Self, mut __f: GeneratorSet_Pick_Lambda) {
        __function___policy_func_fn_9497b::__function_ctor_Lambda_0_Lambda_ref_460_110eb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_541a8(this: *mut Self, mut __f: InsertMutator_PickGenerator_Lambda) {
        __function___policy_func_fn_9497b::__function_ctor_Lambda_0_Lambda_ref_460_2fb3b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_46bab {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2f857(
        this: *mut Self,
        mut __f: Selector_Mutator_PickRelated_Lambda,
    ) {
        __function___policy_func_fn_384ba::__function_ctor_Lambda_0_Lambda_ref_460_7318e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_70cee(this: *mut Self, mut __f: MutatorSet_Pick_Lambda) {
        __function___policy_func_fn_384ba::__function_ctor_Lambda_0_Lambda_ref_460_dea03(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_8027d {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_10501(
        this: *mut Self,
        mut __f: Selector_const_Program_PickRelated_Lambda,
    ) {
        __function___policy_func_fn_d20ba::__function_ctor_Lambda_0_Lambda_ref_460_b3d1e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_be25e(this: *mut Self, mut __f: Corpus_Pick_Lambda) {
        __function___policy_func_fn_d20ba::__function_ctor_Lambda_0_Lambda_ref_460_21a3e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1dd56(this: *mut Self, mut __f: Corpus_PickPartner_Lambda) {
        __function___policy_func_fn_d20ba::__function_ctor_Lambda_0_Lambda_ref_460_a8a4c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_59488 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_91a87(this: *mut Self, mut __f: Run_Lambda_254) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_df58d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_80806(this: *mut Self, mut __f: Run_Lambda_265) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_62748(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c2fee(this: *mut Self, __f: *mut Run_Lambda_282) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_20be0(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8801b(this: *mut Self, mut __f: Run_Lambda_290) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_a53f5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f7a7c(
        this: *mut Self,
        mut __f: RunCoverageCounterChecks_Lambda_897,
    ) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_4cdfa(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_40304(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1002) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_d3f88(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_39d7f(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1016) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_239f3(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e952f(this: *mut Self, mut __f: Shell_Reduce_Lambda_1027) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_24e63(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_79c15(this: *mut Self, mut __f: Shell_Reduce_Lambda_992) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_ab646(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a7ded(this: *mut Self, mut __f: Worker_Commit_Lambda_1073) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_7e46d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e0ecc(this: *mut Self, mut __f: Worker_ProcessCrash_Lambda_1625) {
        __function___policy_func_fn_371f9::__function_ctor_Lambda_0_Lambda_ref_460_40e7a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_9df7b {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_09347(
        this: *mut Self,
        mut __f: RuntimeAssistedMutator_FindProbe_Lambda,
    ) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_7593c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0882e(
        this: *mut Self,
        mut __f: ExpressionMutator_MutateAccessor_Lambda,
    ) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_c3eab(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f57c9(this: *mut Self, mut __f: CallMutator_Mutate_Lambda) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_b54c8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_49ce9(this: *mut Self, mut __f: SpliceMutator_Mutate_Lambda) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_08f33(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_691c6(this: *mut Self, mut __f: OperationMutator_Mutate_Lambda) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_af919(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c43d5(this: *mut Self, mut __f: InputMutator_Mutate_Lambda) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_027ed(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3485f(this: *mut Self, mut __f: RemoveMutator_RemoveElement_Lambda) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_3062b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fdee4(this: *mut Self, mut __f: ProbingMutator_Mutate_Lambda_197) {
        __function___policy_func_fn_7ebc8::__function_ctor_Lambda_0_Lambda_ref_460_c7247(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_78d48 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ec09f(this: *mut Self, mut __f: GenJitOptimize_Lambda_2037) {
        __function___policy_func_fn_5519b::__function_ctor_Lambda_0_Lambda_ref_460_634e4(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_82c20(this: *mut Self, mut __f: GenLazyDeopt_Lambda_2598) {
        __function___policy_func_fn_5519b::__function_ctor_Lambda_0_Lambda_ref_460_77154(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_53e4b {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2d86b(this: *mut Self, mut __f: RunSelftest_Lambda_1274) {
        __function___policy_func_fn_ba50e::__function_ctor_Lambda_0_Lambda_ref_460_5e3de(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fddd1(this: *mut Self, mut __f: Worker_Start_Lambda) {
        __function___policy_func_fn_ba50e::__function_ctor_Lambda_0_Lambda_ref_460_98a7e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_44e11 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_89de2(this: *mut Self, mut __f: CheckAdaptiveWindow_Lambda_541) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_c404d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8ec10(this: *mut Self, mut __f: Worker_FuzzOne_Lambda) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_004b3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_69b7d {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: GeneratorSet_CreateDefault_Lambda) {
        __function___policy_func_fn_8b079::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_acf67 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: ScopeAnalysis_Dump_Lambda) {
        __function___policy_func_fn_07e39::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_53e4b {
    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_b9da7(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_591e5(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_83cfe(this: *mut Self, __f: *mut Self) -> *mut Self {
        __function___policy_func_fn_ba50e::op_assign___policy_func_fn_ref(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }
}

impl __Cr_function_fn_44e11 {
    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_d2b97(this: *mut Self, __f: *mut Self) -> *mut Self {
        __function___policy_func_fn_54a6b::op_assign___policy_func_fn_ref(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn op_assign_Lambda_void(this: *mut Self, __f: *mut Worker_ProcessCrash_Lambda_1600) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_70687(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }
}

impl __Cr_function_fn_59488 {
    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_3e1bf(
        this: *mut Self,
        __f: *mut Run_Lambda_254,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_91a87(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_56900(
        this: *mut Self,
        __f: *mut Run_Lambda_265,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_80806(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_68b21(
        this: *mut Self,
        __f: *mut Run_Lambda_282,
    ) -> *mut Self {
        {
            rt::temp!(t_2, Run_Lambda_282);
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_c2fee(t_1.p(), {
                Run_Lambda_282::local_ctor_Lambda_ref_0a12d(t_2.p(), __f);
                t_2.live()
            });
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_1687d(
        this: *mut Self,
        __f: *mut Run_Lambda_290,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_8801b(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_bc97c(
        this: *mut Self,
        __f: *mut Shell_Reduce_Lambda_1002,
    ) -> *mut Self {
        {
            rt::temp!(t_2, Shell_Reduce_Lambda_1002);
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_40304(t_1.p(), {
                Shell_Reduce_Lambda_1002::local_ctor_Lambda_ref_abe1b(t_2.p(), __f);
                t_2.live()
            });
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_eeb39(
        this: *mut Self,
        __f: *mut Shell_Reduce_Lambda_1016,
    ) -> *mut Self {
        {
            rt::temp!(t_2, Shell_Reduce_Lambda_1016);
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_39d7f(t_1.p(), {
                Shell_Reduce_Lambda_1016::local_ctor_Lambda_ref_dafdb(t_2.p(), __f);
                t_2.live()
            });
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_864c3(
        this: *mut Self,
        __f: *mut Shell_Reduce_Lambda_1027,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_e952f(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_7ecbe(
        this: *mut Self,
        __f: *mut Shell_Reduce_Lambda_992,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_79c15(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }
}

impl __Cr_function_fn_53e4b {
    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_caeb0(
        this: *mut Self,
        __f: *mut RunSelftest_Lambda_1274,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_2d86b(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_226a6(
        this: *mut Self,
        __f: *mut Worker_Start_Lambda,
    ) -> *mut Self {
        {
            rt::large_temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_fddd1(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }
}

impl __Cr_function_fn_76416 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_c2008::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_fcf10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_9497b::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_46bab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_384ba::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_8027d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_d20ba::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_59488 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_371f9::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_9df7b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_7ebc8::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_78d48 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_5519b::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_69b7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_8b079::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_acf67 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_07e39::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __function___policy_func_fn_21674::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }
}

impl __Cr_function_fn_59488 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __function___policy_func_fn_371f9::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }
}

impl __Cr_function_fn_53e4b {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __function___policy_func_fn_ba50e::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __function___policy_func_fn_21674::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_76416 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const FakeComponent) -> bool {
        __function___policy_func_fn_c2008::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_fcf10 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Generator) -> bool {
        __function___policy_func_fn_9497b::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_46bab {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Mutator) -> bool {
        __function___policy_func_fn_384ba::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_8027d {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Program) -> bool {
        __function___policy_func_fn_d20ba::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_59488 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const string) -> bool {
        __function___policy_func_fn_371f9::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_9df7b {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Node) -> bool {
        __function___policy_func_fn_7ebc8::call(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_fn_78d48 {
    #[inline]
    pub unsafe fn call(ret: *mut vector_Expression_ptr, this: *const Self) {
        __function___policy_func_fn_5519b::call(ret, &raw const (*this).__f_);
    }
}

impl __Cr_function_fn_69b7d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const i8,
        __args_2: *const i8,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector_Statement_ptr) -> bool>,
    ) {
        __function___policy_func_fn_8b079::call(
            &raw const (*this).__f_,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __Cr_function_fn_acf67 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Scope, __args_2: i32) {
        __function___policy_func_fn_07e39::call(&raw const (*this).__f_, __args, __args_2);
    }
}
