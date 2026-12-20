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
    __Cr___invoke_r_bool_Lambda_ref_Generator_ref_Lambda_ref_Generator_ref_355_e3dd3,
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
    __invoke_r_bool_Lambda_ref_0014, __invoke_r_bool_Lambda_ref_853b, __invoke_r_bool_Lambda_ref_Mutator_ref,
    __invoke_r_usize_Lambda_ref, __invoke_r_void_Lambda_ref, __invoke_r_void_Lambda_ref_a9f3,
    __invoke_r_void_Lambda_ref_fced,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::Selector_PickRelated_Lambda;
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
    __Cr___throw_bad_function_call_d0da3, __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9,
    __Cr_function_fn_acf67, __Cr_function_fn_d0930, __function___policy_func_fn_07e39,
    __function___policy_func_fn_371f9, __function___policy_func_fn_384ba, __function___policy_func_fn_7ebc8,
    __function___policy_func_fn_8b079, __function___policy_func_fn_9497b, __function___policy_func_fn_c2008,
    __function___policy_func_fn_d20ba, __is_null, __policy, __policy_func, __policy_storage,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::invoke::__invoke_r_Lambda_ref_T_355;
use crate::lib::__vector::vector::{__Cr_vector_Expression_ptr_1a37f, __Cr_vector_Statement_ptr_35b77, vector_string};
use crate::lib::string::string;
use crate::lib::typeinfo::type_info;

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_b6072() -> *const Self {
        __function___policy___create_Lambda___policy_381_345c9.p()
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
    pub unsafe fn __function___create_Lambda_367_0f077() -> *const Self {
        __function___policy___create_Lambda___policy_381_d92af.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_16ed6() -> *const Self {
        __function___policy___create_Lambda___policy_381_7ff5e.p()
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
    pub unsafe fn __function___create_Lambda_367_c4936() -> *const Self {
        __function___policy___create_Lambda___policy_381_9654c.p()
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
    pub unsafe fn __function___create_Lambda_367_df6dd() -> *const Self {
        __function___policy___create_Lambda___policy_381_703e1.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_65176() -> *const Self {
        __function___policy___create_Lambda___policy_381_274d5.p()
    }
}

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
    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_1d6b4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Run_Lambda_254>(p0)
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

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f73ff(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Run_Lambda_290>(p0)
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

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c0540(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Shell_Reduce_Lambda_992>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c19f5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Selector_PickRelated_Lambda<Generator, *mut Generator>>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_6c26d(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f262a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Selector_PickRelated_Lambda<Mutator, *mut Mutator>>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_81ff2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Selector_PickRelated_Lambda<Program, *const Program>>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e06b6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Worker_Commit_Lambda_1073>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_7b004(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Worker_ProcessCrash_Lambda_1625>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_952ae(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Worker_FuzzOne_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e992b(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<GenJitOptimize_Lambda_2037>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c1fbd(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<InputMutator_Mutate_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3eb5a(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Run_Lambda_254>(p0)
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

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_6a84a(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Run_Lambda_290>(p0)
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

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_9e508(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Shell_Reduce_Lambda_992>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_43e19(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Selector_PickRelated_Lambda<Mutator, *mut Mutator>>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_efb3b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_181cc(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Selector_PickRelated_Lambda<Generator, *mut Generator>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_c1163(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Selector_PickRelated_Lambda<Program, *const Program>>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_d915e(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Worker_Commit_Lambda_1073>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_1b3e2(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Worker_ProcessCrash_Lambda_1625>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_7b96f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Worker_FuzzOne_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_b3202(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<GenJitOptimize_Lambda_2037>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_77464(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<InputMutator_Mutate_Lambda>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_1cb49(p1: *const __policy_storage) -> bool {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_337f7(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Worker_ProcessCrash_Lambda_1600;
        __invoke_r_bool_Lambda_ref(func)
    }

    #[inline]
    pub unsafe fn __function_new_2b988() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_1cb49),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_28b62(
        this: *mut Self,
        __f: *mut Worker_ProcessCrash_Lambda_1600,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Worker_ProcessCrash_Lambda_1600>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_337f7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_ProcessCrash_Lambda_1600, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Worker_ProcessCrash_Lambda_1600>()) as *mut Worker_ProcessCrash_Lambda_1600,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_371f9 {
    #[inline]
    pub unsafe fn __empty_func_string_ref(p1: *const __policy_storage, p2: *const string) -> bool {
        __Cr___throw_bad_function_call_d0da3()
    }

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

    #[inline]
    pub unsafe fn __function_new_0a483() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_string_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_df58d(this: *mut Self, __f: *mut Run_Lambda_254) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Run_Lambda_254>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_d1934);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b6072();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if __is_null::<*const Run_Lambda_265>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_92ee3);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const Run_Lambda_282>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_75f93);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f7b7d();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            Run_Lambda_282::local_ctor_Lambda_ref_0a12d(&raw mut (*this).__buf_.__small as *mut Run_Lambda_282, __f);
        } else {
            let p_2 = rt::operator_new(size_of::<Run_Lambda_282>()) as *mut Run_Lambda_282;
            Run_Lambda_282::local_ctor_Lambda_ref_0a12d(p_2, __f);
            *(*this).__buf_.__large() = p_2 as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a53f5(this: *mut Self, __f: *mut Run_Lambda_290) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Run_Lambda_290>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_3092c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c2f0b();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if __is_null::<*const RunCoverageCounterChecks_Lambda_897>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_cae00);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut RunCoverageCounterChecks_Lambda_897;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<RunCoverageCounterChecks_Lambda_897>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d3f88(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1002) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Shell_Reduce_Lambda_1002>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_b7c50);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0f077();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            Shell_Reduce_Lambda_1002::local_ctor_Lambda_ref_abe1b(
                &raw mut (*this).__buf_.__small as *mut Shell_Reduce_Lambda_1002,
                __f,
            );
        } else {
            let p_2 = rt::operator_new(size_of::<Shell_Reduce_Lambda_1002>()) as *mut Shell_Reduce_Lambda_1002;
            Shell_Reduce_Lambda_1002::local_ctor_Lambda_ref_abe1b(p_2, __f);
            *(*this).__buf_.__large() = p_2 as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_239f3(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1016) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Shell_Reduce_Lambda_1016>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_0d9a8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_16ed6();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            Shell_Reduce_Lambda_1016::local_ctor_Lambda_ref_dafdb(
                &raw mut (*this).__buf_.__small as *mut Shell_Reduce_Lambda_1016,
                __f,
            );
        } else {
            let p_2 = rt::operator_new(size_of::<Shell_Reduce_Lambda_1016>()) as *mut Shell_Reduce_Lambda_1016;
            Shell_Reduce_Lambda_1016::local_ctor_Lambda_ref_dafdb(p_2, __f);
            *(*this).__buf_.__large() = p_2 as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_24e63(this: *mut Self, __f: *mut Shell_Reduce_Lambda_1027) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Shell_Reduce_Lambda_1027>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_95acc);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const Shell_Reduce_Lambda_992>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_2681b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0701d();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if __is_null::<*const Worker_Commit_Lambda_1073>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_716ca);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c4936();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if __is_null::<*const Worker_ProcessCrash_Lambda_1625>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_string_ref_450_d2e05);
        (*this).__policy_ = __policy::__function___create_Lambda_367_dbbd9();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_ProcessCrash_Lambda_1625, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Worker_ProcessCrash_Lambda_1625>()) as *mut Worker_ProcessCrash_Lambda_1625,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_9006b(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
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
        let func = *(*__buf).__large() as *mut Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>;
        __invoke_r_Lambda_ref_T_355::<FakeComponent>(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d616d(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindow_Lambda_556,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CheckAdaptiveWindow_Lambda_556>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_6e248);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const CheckAdaptiveWindow_Lambda_563>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_75a24);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut CheckAdaptiveWindow_Lambda_563;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CheckAdaptiveWindow_Lambda_563>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_25c5b(
        this: *mut Self,
        __f: *mut Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_FakeComponent_ref_450_95a3b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9a628();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>>())
                    as *mut Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_520cc(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9497b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_8f549(
        __buf: *const __policy_storage,
        __args: *const Generator,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_PickRelated_Lambda<Generator, *mut Generator>;
        __invoke_r_Lambda_ref_T_355::<Generator>(func, __args)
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

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7ee12(
        this: *mut Self,
        __f: *mut Selector_PickRelated_Lambda<Generator, *mut Generator>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Selector_PickRelated_Lambda<Generator, *mut Generator>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_8f549);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0a5b8();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut Selector_PickRelated_Lambda<Generator, *mut Generator>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_PickRelated_Lambda<Generator, *mut Generator>>())
                    as *mut Selector_PickRelated_Lambda<Generator, *mut Generator>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_110eb(this: *mut Self, __f: *mut GeneratorSet_Pick_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GeneratorSet_Pick_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_f03b2);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const InsertMutator_PickGenerator_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Generator_ref_450_923b6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut InsertMutator_PickGenerator_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<InsertMutator_PickGenerator_Lambda>())
                    as *mut InsertMutator_PickGenerator_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_43832(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_384ba {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_baf5f(
        __buf: *const __policy_storage,
        __args: *const Mutator,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_PickRelated_Lambda<Mutator, *mut Mutator>;
        __invoke_r_Lambda_ref_T_355::<Mutator>(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_a1cdc(
        __buf: *const __policy_storage,
        __args: *const Mutator,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MutatorSet_Pick_Lambda;
        __invoke_r_bool_Lambda_ref_Mutator_ref(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7318e(
        this: *mut Self,
        __f: *mut Selector_PickRelated_Lambda<Mutator, *mut Mutator>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Selector_PickRelated_Lambda<Mutator, *mut Mutator>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_baf5f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fab13();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut Selector_PickRelated_Lambda<Mutator, *mut Mutator>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_PickRelated_Lambda<Mutator, *mut Mutator>>())
                    as *mut Selector_PickRelated_Lambda<Mutator, *mut Mutator>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dea03(this: *mut Self, __f: *mut MutatorSet_Pick_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MutatorSet_Pick_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Mutator_ref_450_a1cdc);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MutatorSet_Pick_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<MutatorSet_Pick_Lambda>()) as *mut MutatorSet_Pick_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_01aec(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d20ba {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Program_ref_450_41d94(
        __buf: *const __policy_storage,
        __args: *const Program,
    ) -> bool {
        let func = *(*__buf).__large() as *mut Selector_PickRelated_Lambda<Program, *const Program>;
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

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b3d1e(
        this: *mut Self,
        __f: *mut Selector_PickRelated_Lambda<Program, *const Program>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Selector_PickRelated_Lambda<Program, *const Program>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Program_ref_450_41d94);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d714a();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut Selector_PickRelated_Lambda<Program, *const Program>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Selector_PickRelated_Lambda<Program, *const Program>>())
                    as *mut Selector_PickRelated_Lambda<Program, *const Program>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_21a3e(this: *mut Self, __f: *mut Corpus_Pick_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Corpus_Pick_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Program_ref_450_598e3);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Corpus_Pick_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Corpus_Pick_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a8a4c(this: *mut Self, __f: *mut Corpus_PickPartner_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Corpus_PickPartner_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Program_ref_450_f8f5f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Corpus_PickPartner_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Corpus_PickPartner_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_c91a4(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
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

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7593c(
        this: *mut Self,
        __f: *mut RuntimeAssistedMutator_FindProbe_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const RuntimeAssistedMutator_FindProbe_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_5a498);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const ExpressionMutator_MutateAccessor_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_c7be1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const CallMutator_Mutate_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_dc341);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const SpliceMutator_Mutate_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_2fd8b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const OperationMutator_Mutate_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_0ccf3);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const InputMutator_Mutate_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_ea992);
        (*this).__policy_ = __policy::__function___create_Lambda_367_65176();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if __is_null::<*const RemoveMutator_RemoveElement_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_af24c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const ProbingMutator_Mutate_Lambda_197>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_85a36);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ProbingMutator_Mutate_Lambda_197, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ProbingMutator_Mutate_Lambda_197>())
                    as *mut ProbingMutator_Mutate_Lambda_197,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_022aa(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ce8f6(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        __buf: *const __policy_storage,
    ) {
        let func = *(*__buf).__large() as *mut GenJitOptimize_Lambda_2037;
        __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_b07fd(ret, func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ca6ad(
        ret: *mut __Cr_vector_Expression_ptr_1a37f,
        __buf: *const __policy_storage,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GenLazyDeopt_Lambda_2598;
        __Cr___invoke_r_vector_Expression_ptr_Lambda_ref_Lambda_ref_355_4f506(ret, func);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_634e4(this: *mut Self, __f: *mut GenJitOptimize_Lambda_2037) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GenJitOptimize_Lambda_2037>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ce8f6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_df6dd();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
        if __is_null::<*const GenLazyDeopt_Lambda_2598>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ca6ad);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GenLazyDeopt_Lambda_2598, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GenLazyDeopt_Lambda_2598>()) as *mut GenLazyDeopt_Lambda_2598,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_91873(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_d8c67(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut vector_string, *const __policy_storage)> {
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

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5e3de(this: *mut Self, __f: *mut RunSelftest_Lambda_1274) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const RunSelftest_Lambda_1274>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_07412);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
        if __is_null::<*const Worker_Start_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ad2df);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Worker_Start_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<Worker_Start_Lambda>()) as *mut Worker_Start_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign___policy_func_fn_ref_c1493(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::__function_op_assign_mutrtcvoid_a724a(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_51a24(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CheckAdaptiveWindow_Lambda_541;
        __invoke_r_usize_Lambda_ref(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c404d(
        this: *mut Self,
        __f: *mut CheckAdaptiveWindow_Lambda_541,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CheckAdaptiveWindow_Lambda_541>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_51a24);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CheckAdaptiveWindow_Lambda_541, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CheckAdaptiveWindow_Lambda_541>()) as *mut CheckAdaptiveWindow_Lambda_541,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign___policy_func_fn_ref_9b4ec(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::__function_op_assign_mutrtcvoid_46abc(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_46abc(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d998d(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut Worker_FuzzOne_Lambda;
        __invoke_r_void_Lambda_ref(func);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_004b3(this: *mut Self, __f: *mut Worker_FuzzOne_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Worker_FuzzOne_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d998d);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3c03f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn __call_func_Lambda___policy_storage_ptr_i8_ptr_i8_ptr_f64_u32_fn_4(
        __buf: *const __policy_storage,
        __args: *const i8,
        __args_3: *const i8,
        __args_4: f64,
        __args_5: u32,
        __args_6: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GeneratorSet_CreateDefault_Lambda;
        __invoke_r_void_Lambda_ref_fced(func, __args, __args_3, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_540ec(
        this: *mut Self,
        __f: *mut GeneratorSet_CreateDefault_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GeneratorSet_CreateDefault_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda___policy_storage_ptr_i8_ptr_i8_ptr_f64_u32_fn_4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GeneratorSet_CreateDefault_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GeneratorSet_CreateDefault_Lambda>())
                    as *mut GeneratorSet_CreateDefault_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_3383d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn call_i8_ptr_ref(
        this: *const Self,
        __args: *const i8,
        __args_2: *const i8,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3, __args_4, __args_5);
    }
}

impl __function___policy_func_fn_07e39 {
    #[inline]
    pub unsafe fn __call_func_Lambda_Scope_ptr(__buf: *const __policy_storage, __args: *const Scope, __args_3: i32) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeAnalysis_Dump_Lambda;
        __invoke_r_void_Lambda_ref_a9f3(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6197c(this: *mut Self, __f: *mut ScopeAnalysis_Dump_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ScopeAnalysis_Dump_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_Scope_ptr);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ScopeAnalysis_Dump_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeAnalysis_Dump_Lambda>()) as *mut ScopeAnalysis_Dump_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_2b6cd(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*const FakeComponent, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const FakeComponent, bool>) {
        __Cr_function_8eaa9::<*const FakeComponent, bool>::__Cr_dtor_ef526(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*const Generator, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const Generator, bool>) {
        __Cr_function_8eaa9::<*const Generator, bool>::__Cr_dtor_f40d1(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*const Mutator, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const Mutator, bool>) {
        __Cr_function_8eaa9::<*const Mutator, bool>::__Cr_dtor_a3964(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*const Program, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const Program, bool>) {
        __Cr_function_8eaa9::<*const Program, bool>::__Cr_dtor_8356a(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*const string, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const string, bool>) {
        __Cr_function_8eaa9::<*const string, bool>::__Cr_dtor_fbf03(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut Node, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut Node, bool>) {
        __Cr_function_8eaa9::<*mut Node, bool>::__Cr_dtor_9c963(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>) {
        __Cr_function_703b7::<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage>::__Cr_dtor_b4cd3(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*mut vector_string, *const __policy_storage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*mut vector_string, *const __policy_storage>) {
        __Cr_function_703b7::<*mut vector_string, *const __policy_storage>::__Cr_dtor_a99a7(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_fn {
    pub __f_: __function___policy_func_fn_8b079,
}

impl rt::Destroy for function_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_fn) { function_fn::dtor(this) }
}

impl rt::Destroy for __Cr_function_fn_acf67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_acf67) { __Cr_function_fn_acf67::__Cr_dtor_aea12(this) }
}

impl __Cr_function_7c2b3<bool> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn __Cr_new_57e94() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_new_2b988() }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_70687(this: *mut Self, mut __f: Worker_ProcessCrash_Lambda_1600) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_ctor_Lambda_0_Lambda_ref_460_28b62(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_6ae94(
        this: *mut Self,
        __f: *mut Worker_ProcessCrash_Lambda_1600,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_70687(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }
}

impl __Cr_function_8eaa9<*const string, bool> {
    #[inline]
    pub unsafe fn __Cr_new_5d296() -> Self { Self { __f_: __function___policy_func_fn_371f9::__function_new_0a483() } }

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

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_3e1bf(
        this: *mut Self,
        __f: *mut Run_Lambda_254,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_79c15(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fbf03(this: *mut Self) {
        __function___policy_func_fn_371f9::__function_dtor_9006b(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_9fa4c(p1: *mut Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage)>::__function_new___policy_func_fn_ref_91873(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ec09f(this: *mut Self, mut __f: GenJitOptimize_Lambda_2037) {
        __policy_func::<unsafe fn(*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_634e4(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_82c20(this: *mut Self, mut __f: GenLazyDeopt_Lambda_2598) {
        __policy_func::<unsafe fn(*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_77154(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b4cd3(this: *mut Self) {
        __policy_func::<unsafe fn(*mut __Cr_vector_Expression_ptr_1a37f, *const __policy_storage)>::__function_dtor_d8c67(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*const FakeComponent, bool> {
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
        mut __f: Selector_PickRelated_Lambda<FakeComponent, *mut FakeComponent>,
    ) {
        __function___policy_func_fn_c2008::__function_ctor_Lambda_0_Lambda_ref_460_25c5b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ef526(this: *mut Self) {
        __function___policy_func_fn_c2008::__function_dtor_520cc(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*const Generator, bool> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d69d4(
        this: *mut Self,
        mut __f: Selector_PickRelated_Lambda<Generator, *mut Generator>,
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

    #[inline]
    pub unsafe fn __Cr_dtor_f40d1(this: *mut Self) {
        __function___policy_func_fn_9497b::__function_dtor_43832(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*const Mutator, bool> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2f857(
        this: *mut Self,
        mut __f: Selector_PickRelated_Lambda<Mutator, *mut Mutator>,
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

    #[inline]
    pub unsafe fn __Cr_dtor_a3964(this: *mut Self) {
        __function___policy_func_fn_384ba::__function_dtor_01aec(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*const Program, bool> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_10501(
        this: *mut Self,
        mut __f: Selector_PickRelated_Lambda<Program, *const Program>,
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

    #[inline]
    pub unsafe fn __Cr_dtor_8356a(this: *mut Self) {
        __function___policy_func_fn_d20ba::__function_dtor_c91a4(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut Node, bool> {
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

    #[inline]
    pub unsafe fn __Cr_dtor_9c963(this: *mut Self) {
        __function___policy_func_fn_7ebc8::__function_dtor_022aa(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*mut vector_string, *const __policy_storage> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2d86b(this: *mut Self, mut __f: RunSelftest_Lambda_1274) {
        __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_5e3de(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fddd1(this: *mut Self, mut __f: Worker_Start_Lambda) {
        __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_98a7e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_b9da7(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_591e5(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_83cfe(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_op_assign___policy_func_fn_ref_c1493(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_caeb0(
        this: *mut Self,
        __f: *mut RunSelftest_Lambda_1274,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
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
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_fddd1(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }
}

impl __Cr_function_7c2b3<usize> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_89de2(this: *mut Self, mut __f: CheckAdaptiveWindow_Lambda_541) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_c404d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_d2b97(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_op_assign___policy_func_fn_ref_9b4ec(
            &raw mut (*this).__f_,
            &raw mut (*__f).__f_,
        );
        this
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8ec10(this: *mut Self, mut __f: Worker_FuzzOne_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_004b3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl function_fn {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: GeneratorSet_CreateDefault_Lambda) {
        __function___policy_func_fn_8b079::__function_ctor_Lambda_0_Lambda_ref_460_540ec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __function___policy_func_fn_8b079::__function_dtor_3383d(&raw mut (*this).__f_);
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const i8,
        __args_2: *const i8,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ) {
        __function___policy_func_fn_8b079::call_i8_ptr_ref(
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
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_97dec(this: *mut Self, mut __f: ScopeAnalysis_Dump_Lambda) {
        __function___policy_func_fn_07e39::__function_ctor_Lambda_0_Lambda_ref_460_6197c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_aea12(this: *mut Self) {
        __function___policy_func_fn_07e39::__function_dtor_2b6cd(&raw mut (*this).__f_);
    }
}
