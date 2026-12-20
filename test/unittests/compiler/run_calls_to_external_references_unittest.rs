// Copyright 2014 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/run-calls-to-external-references-unittest.cc

use crate::lib::__math::traits::isnan;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3e98_d3e98, __Cr_unique_ptr_6d55_d6d55, __Cr_unique_ptr_6eb9_a6eb9, __Cr_unique_ptr_98d9_d98d9,
    __Cr_unique_ptr_b974_eb974, __Cr_unique_ptr_d98d_2d98d, make_unique_T_712, unique_ptr_01fe, unique_ptr_096e,
    unique_ptr_281c, unique_ptr_2972, unique_ptr_29a4, unique_ptr_35d3, unique_ptr_373e, unique_ptr_3942,
    unique_ptr_5021, unique_ptr_5418, unique_ptr_548a, unique_ptr_5c38, unique_ptr_7206, unique_ptr_75c0,
    unique_ptr_7b38, unique_ptr_7cbc, unique_ptr_81cc, unique_ptr_84b6, unique_ptr_850f, unique_ptr_8708,
    unique_ptr_8a65, unique_ptr_ac82, unique_ptr_ae57, unique_ptr_cfc1, unique_ptr_d4f0,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::initializer_list::initializer_list_pair_MachineType_Node_ptr;
use crate::lib::string::basic_string;
use crate::src::api::api::ApiFunction;
use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineType, machine_representation, machine_semantic};
use crate::src::common::globals::kSystemPointerSize;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::copies::base::bits::{CountPopulation_u32, CountPopulation_usize, CountTrailingZeros_u32_32};
use crate::src::copies::base::logging::{CmpEQImpl_isize_i32, CmpEQImpl_isize_isize};
use crate::src::wasm::wasm_external_refs::{
    f32_ceil_wrapper, f32_floor_wrapper, f32_nearest_int_wrapper, f32_trunc_wrapper, f64_ceil_wrapper,
    f64_floor_wrapper, f64_nearest_int_wrapper, f64_trunc_wrapper, float32_to_int64_wrapper, float32_to_uint64_wrapper,
    float64_pow_wrapper, float64_to_int64_wrapper, float64_to_uint64_wrapper, int64_to_float32_wrapper,
    int64_to_float64_wrapper, uint64_to_float32_wrapper, uint64_to_float64_wrapper,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, RawMachineAssemblerTester_isize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RunCallsToExternalReferencesTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn isnan_f32(value: f32) -> bool { isnan(value) }

pub unsafe fn isnan_f64(value: f64) -> bool { crate::lib::__math::traits::isnan_f64(value) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub Setup: unsafe fn(*mut RunCallsToExternalReferencesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_VTABLE: rt::Const<(rt::VTable<RunCallsToExternalReferencesTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunCallsToExternalReferencesTest_vtable {
            destroy: RunCallsToExternalReferencesTest::dtor,
            delete: |p0| unsafe {
                RunCallsToExternalReferencesTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunCallsToExternalReferencesTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run_calls_to_external_references_unittest_TestExternalReference_ConvertOp_ExternalReference_fn_T_45_0a2b7<
        InType: Copy,
    >(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: base_Vector_d161b<InType>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
            &raw mut (*m).base.base_RawMachineAssembler,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 4356),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                4356,
                BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m),
            );
            rt::check!(_cmp, V8_Fatal, c"4356 == m.Call()");
            let output = base_ReadUnalignedValue_usize_28_77a81::<f64>(buffer_addr);
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = base_ReadUnalignedValue_usize_28_77a81::<f64>(buffer_addr);
            let _cmp = CmpEQImpl_f64_f64(expected_output, output);
            rt::check!(_cmp, V8_Fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn run_calls_to_external_references_unittest_TestExternalReference_ConvertOp_ExternalReference_fn_T_45_6b70d<
        InType: Copy,
    >(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: base_Vector_d161b<InType>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
            &raw mut (*m).base.base_RawMachineAssembler,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 4356),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                4356,
                BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m),
            );
            rt::check!(_cmp, V8_Fatal, c"4356 == m.Call()");
            let output = base_ReadUnalignedValue_usize_28_77a81::<f32>(buffer_addr);
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = base_ReadUnalignedValue_usize_28_77a81::<f32>(buffer_addr);
            let _cmp = CmpEQImpl_f32_f32(expected_output, output);
            rt::check!(_cmp, V8_Fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn run_calls_to_external_references_unittest_TestExternalReference_ConvertOpWithOutputAndReturn_ExternalReference_fn_T_74_b4195<
        InType: Copy,
    >(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> i32>,
        inputs: base_Vector_d161b<InType>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
                &raw mut (*m).base.base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineType::Pointer(),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*m).base.base_RawMachineAssembler,
                        &raw mut buffer as *mut rt::c_void,
                    ),
                ),
            ),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            let ret_ = BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m);
            let output = base_ReadUnalignedValue_usize_28_77a81::<isize>(buffer_addr);
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            let expected_ret: i32 = rt::known(wrapper)(buffer_addr);
            let expected_output = base_ReadUnalignedValue_usize_28_77a81::<isize>(buffer_addr);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected_ret, ret_);
            rt::check!(_cmp, V8_Fatal, c"expected_ret == ret");
            let _cmp = CmpEQImpl_isize_isize(expected_output, output);
            rt::check!(_cmp, V8_Fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn run_calls_to_external_references_unittest_TestExternalReference_ConvertOpWithOutputAndReturn_ExternalReference_fn_T_74_3bf17<
        InType: Copy,
    >(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> i32>,
        inputs: base_Vector_d161b<InType>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
                &raw mut (*m).base.base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineType::Pointer(),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*m).base.base_RawMachineAssembler,
                        &raw mut buffer as *mut rt::c_void,
                    ),
                ),
            ),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            let ret_ = BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m);
            let output = base_ReadUnalignedValue_usize_28_77a81::<usize>(buffer_addr);
            base_WriteUnalignedValue_usize_T_53_e5471::<InType>(buffer_addr, input);
            let expected_ret: i32 = rt::known(wrapper)(buffer_addr);
            let expected_output = base_ReadUnalignedValue_usize_28_77a81::<usize>(buffer_addr);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(expected_ret, ret_);
            rt::check!(_cmp, V8_Fatal, c"expected_ret == ret");
            let _cmp = CmpEQImpl_usize_usize(expected_output, output);
            rt::check!(_cmp, V8_Fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn TestExternalReference_ConvertOpWithReturn_u32_u32_Vector_const_i32(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(u32) -> u32>,
        inputs: base_Vector_d161b<i32>,
    ) {
        let input_type = MachineType::Uint32();
        rt::local!(m, BufferedRawMachineAssemblerTester<u32>);
        BufferedRawMachineAssemblerTester::<u32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_2039a(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            input_type,
        );
        let _m = rt::guard(m);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
            m,
            RawMachineAssembler::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
                &raw mut (*m).base.base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                initializer_list_pair_MachineType_Node_ptr {
                    __begin_: &[pair::<MachineType, *mut Node>::__Cr_new_T_T_155_a811d(
                        input_type,
                        BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 0),
                    )] as *const [pair<MachineType, *mut Node>; 1]
                        as *const pair<MachineType, *mut Node>,
                    __size_: 1,
                },
            ),
        );
        for at_1 in rt::each(inputs.begin(), inputs.end()) {
            let input = *at_1 as u32;
            let ret_ = BufferedRawMachineAssemblerTester::<u32>::compiler_Call_u32_u32_155_2fcd4(m, input);
            let expected_ret: u32 = rt::known(wrapper)(input);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected_ret, ret_);
            rt::check!(_cmp, V8_Fatal, c"expected_ret == ret");
        }
    }

    #[inline]
    pub unsafe fn TestExternalReference_ConvertOpWithReturn_usize_u32_Vector_const_isize(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> u32>,
        inputs: base_Vector_d161b<isize>,
    ) {
        let input_type = MachineType::Uint64();
        rt::local!(m, BufferedRawMachineAssemblerTester<u32>);
        BufferedRawMachineAssemblerTester::<u32>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_2039a(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            input_type,
        );
        let _m = rt::guard(m);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        BufferedRawMachineAssemblerTester::<u32>::compiler_Return_Node_ptr_36856(
            m,
            RawMachineAssembler::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
                &raw mut (*m).base.base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                initializer_list_pair_MachineType_Node_ptr {
                    __begin_: &[pair::<MachineType, *mut Node>::__Cr_new_T_T_155_a811d(
                        input_type,
                        BufferedRawMachineAssemblerTester::<u32>::Parameter(m, 0),
                    )] as *const [pair<MachineType, *mut Node>; 1]
                        as *const pair<MachineType, *mut Node>,
                    __size_: 1,
                },
            ),
        );
        for at_1 in rt::each(inputs.begin(), inputs.end()) {
            let input = *at_1 as usize;
            let ret_ = BufferedRawMachineAssemblerTester::<u32>::compiler_Call_usize_usize_155_03299(m, input);
            let expected_ret: u32 = rt::known(wrapper)(input);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected_ret, ret_);
            rt::check!(_cmp, V8_Fatal, c"expected_ret == ret");
        }
    }

    #[inline]
    pub unsafe fn TestExternalReference_UnOp_f64_Vector_const_f64(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: base_Vector_d161b<f64>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
            &raw mut (*m).base.base_RawMachineAssembler,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 4356),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            base_WriteUnalignedValue_usize_T_53_e5471::<f64>(buffer_addr, input);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                4356,
                BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m),
            );
            rt::check!(_cmp, V8_Fatal, c"4356 == m.Call()");
            let output = base_ReadUnalignedValue_usize_28_77a81::<f64>(buffer_addr);
            base_WriteUnalignedValue_usize_T_53_e5471::<f64>(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = base_ReadUnalignedValue_usize_28_77a81::<f64>(buffer_addr);
            if isnan_f64(expected_output) && isnan_f64(output) {
                continue;
            }
            let _cmp = CmpEQImpl_f64_f64(expected_output, output);
            rt::check!(_cmp, V8_Fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn TestExternalReference_UnOp_f32_Vector_const_f32(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: base_Vector_d161b<f32>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 4] = [0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
            &raw mut (*m).base.base_RawMachineAssembler,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 4356),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            base_WriteUnalignedValue_usize_T_53_e5471::<f32>(buffer_addr, input);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                4356,
                BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m),
            );
            rt::check!(_cmp, V8_Fatal, c"4356 == m.Call()");
            let output = base_ReadUnalignedValue_usize_28_77a81::<f32>(buffer_addr);
            base_WriteUnalignedValue_usize_T_53_e5471::<f32>(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = base_ReadUnalignedValue_usize_28_77a81::<f32>(buffer_addr);
            if isnan_f32(expected_output) && isnan_f32(output) {
                continue;
            }
            let _cmp = CmpEQImpl_f32_f32(expected_output, output);
            rt::check!(_cmp, V8_Fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn TestExternalReference_BinOp_f64_Vector_const_f64(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: base_Vector_d161b<f64>,
    ) {
        rt::local!(m, BufferedRawMachineAssemblerTester<i32>);
        BufferedRawMachineAssemblerTester::<i32>::compiler_ctor_Isolate_ptr_Zone_ptr_106_96faa(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut buffer: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base.base_RawMachineAssembler, ref_);
        RawMachineAssembler::CallCFunction_pair_MachineType_Node_ptr(
            &raw mut (*m).base.base_RawMachineAssembler,
            function,
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::compiler_Return_Node_ptr_489d4(
            m,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 4356),
        );
        for input1 in rt::values(inputs.begin(), inputs.end()) {
            for input2 in rt::values(inputs.begin(), inputs.end()) {
                base_WriteUnalignedValue_usize_T_53_e5471::<f64>(buffer_addr, input1);
                base_WriteUnalignedValue_usize_T_53_e5471::<f64>(buffer_addr.wrapping_add(size_of::<f64>()), input2);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    4356,
                    BufferedRawMachineAssemblerTester::<i32>::compiler_Call_155_80c42(m),
                );
                rt::check!(_cmp, V8_Fatal, c"4356 == m.Call()");
                let output = base_ReadUnalignedValue_usize_28_77a81::<f64>(buffer_addr);
                base_WriteUnalignedValue_usize_T_53_e5471::<f64>(buffer_addr, input1);
                base_WriteUnalignedValue_usize_T_53_e5471::<f64>(buffer_addr.wrapping_add(size_of::<f64>()), input2);
                rt::known(wrapper)(buffer_addr);
                let expected_output = base_ReadUnalignedValue_usize_28_77a81::<f64>(buffer_addr);
                if isnan_f64(expected_output) && isnan_f64(output) {
                    continue;
                }
                let _cmp = CmpEQImpl_f64_f64(expected_output, output);
                rt::check!(_cmp, V8_Fatal, c"expected_output == output");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32Trunc_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Trunc_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Trunc_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Trunc_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Trunc_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Trunc_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallF32Trunc_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF32Trunc_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF32Trunc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF32Trunc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF32Trunc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_trunc();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f32_Vector_const_f32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_trunc_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF32Trunc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_81cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF32Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_81cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF32Trunc_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallF32Trunc_Test>::internal_new_27929(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF32Trunc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32Floor_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32Floor_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Floor_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Floor_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Floor_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Floor_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Floor_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallF32Floor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF32Floor_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF32Floor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF32Floor_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF32Floor_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF32Floor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF32Floor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF32Floor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF32Floor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_floor();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f32_Vector_const_f32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_floor_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF32Floor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF32Floor_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF32Floor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75c0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF32Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_75c0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF32Floor_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallF32Floor_Test>::internal_new_e4043(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF32Floor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32Ceil_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Ceil_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Ceil_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Ceil_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Ceil_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Ceil_Test),
    pub Setup:
        unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32Ceil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF32Ceil_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF32Ceil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF32Ceil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF32Ceil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_ceil();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f32_Vector_const_f32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_ceil_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF32Ceil_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5021);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF32Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                231,
            ),
            unique_ptr_5021::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF32Ceil_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallF32Ceil_Test>::internal_new_714a8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF32Ceil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_nearest_int();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f32_Vector_const_f32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_nearest_int_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5418);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF32RoundTiesEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_5418::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test,
                >::internal_new_fecaf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF32RoundTiesEven_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64Trunc_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Trunc_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Trunc_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Trunc_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Trunc_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Trunc_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallF64Trunc_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF64Trunc_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF64Trunc_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF64Trunc_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF64Trunc_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_trunc();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f64_Vector_const_f64(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_trunc_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF64Trunc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF64Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_5c38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF64Trunc_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallF64Trunc_Test>::internal_new_6efe1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF64Trunc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64Floor_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64Floor_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Floor_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Floor_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Floor_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Floor_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Floor_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallF64Floor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF64Floor_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF64Floor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF64Floor_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF64Floor_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF64Floor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF64Floor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF64Floor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF64Floor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_floor();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f64_Vector_const_f64(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_floor_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF64Floor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF64Floor_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF64Floor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_98d9_d98d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF64Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                249,
            ),
            __Cr_unique_ptr_98d9_d98d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF64Floor_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallF64Floor_Test>::internal_new_4607a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF64Floor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64Ceil_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Ceil_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Ceil_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Ceil_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Ceil_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Ceil_Test),
    pub Setup:
        unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64Ceil_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF64Ceil_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF64Ceil_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF64Ceil_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF64Ceil_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_ceil();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f64_Vector_const_f64(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_ceil_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF64Ceil_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6eb9_a6eb9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF64Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                255,
            ),
            __Cr_unique_ptr_6eb9_a6eb9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF64Ceil_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallF64Ceil_Test>::internal_new_97f62(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF64Ceil_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_nearest_int();
        RunCallsToExternalReferencesTest::TestExternalReference_UnOp_f64_Vector_const_f64(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_nearest_int_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b974_eb974);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallF64RoundTiesEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                261,
            ),
            __Cr_unique_ptr_b974_eb974::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test,
                >::internal_new_cc7ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallF64RoundTiesEven_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_int64_to_float32();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOp_ExternalReference_fn_T_45_6b70d::<isize>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(int64_to_float32_wrapper), ValueHelper::int64_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac82);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallInt64ToFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_ac82::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test,
                >::internal_new_e5d94d74f4088eed());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallInt64ToFloat32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_uint64_to_float32();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOp_ExternalReference_fn_T_45_6b70d::<usize>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(uint64_to_float32_wrapper), ValueHelper::uint64_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallUint64ToFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                273,
            ),
            unique_ptr_84b6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test,
                >::internal_new_9f6e3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallUint64ToFloat32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_int64_to_float64();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOp_ExternalReference_fn_T_45_0a2b7::<isize>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(int64_to_float64_wrapper), ValueHelper::int64_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallInt64ToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    279,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                279,
            ),
            unique_ptr_ae57::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test,
                >::internal_new_eed85());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallInt64ToFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_uint64_to_float64();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOp_ExternalReference_fn_T_45_0a2b7::<usize>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(uint64_to_float64_wrapper), ValueHelper::uint64_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8708);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallUint64ToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_8708::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test,
                >::internal_new_23a68());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallUint64ToFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float32_to_int64();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOpWithOutputAndReturn_ExternalReference_fn_T_74_b4195::<f32>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(float32_to_int64_wrapper), ValueHelper::float32_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29a4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallFloat32ToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_29a4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test,
                >::internal_new_39e55());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallFloat32ToInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float32_to_uint64();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOpWithOutputAndReturn_ExternalReference_fn_T_74_3bf17::<f32>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(float32_to_uint64_wrapper), ValueHelper::float32_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d4f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallFloat32ToUint64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                297,
            ),
            unique_ptr_d4f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test,
                >::internal_new_4d80b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallFloat32ToUint64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float64_to_int64();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOpWithOutputAndReturn_ExternalReference_fn_T_74_b4195::<f64>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(float64_to_int64_wrapper), ValueHelper::float64_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01fe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallFloat64ToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_01fe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test,
                >::internal_new_27ccd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallFloat64ToInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float64_to_uint64();
        RunCallsToExternalReferencesTest::run_calls_to_external_references_unittest_TestExternalReference_ConvertOpWithOutputAndReturn_ExternalReference_fn_T_74_3bf17::<f64>(this as *mut RunCallsToExternalReferencesTest, ref_, Some(float64_to_uint64_wrapper), ValueHelper::float64_vector());
    }
}

pub static RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35d3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallFloat64ToUint64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_35d3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test,
                >::internal_new_7b1f4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallFloat64ToUint64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_word32_ctz();
        RunCallsToExternalReferencesTest::TestExternalReference_ConvertOpWithReturn_u32_u32_Vector_const_i32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(CountTrailingZeros_u32_32),
            ValueHelper::int32_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7cbc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWord32Ctz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    341,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                341,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                341,
            ),
            unique_ptr_7cbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test>::internal_new_e37fe(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWord32Ctz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Word64 operations are not supported on 32 bit.
        if kSystemPointerSize == 4 {
            return;
        }
        let ref_ = ExternalReference::wasm_word64_ctz();
        RunCallsToExternalReferencesTest::TestExternalReference_ConvertOpWithReturn_usize_u32_Vector_const_isize(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(CountTrailingZeros_usize_64),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWord64Ctz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_7b38::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test>::internal_new_7c781(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWord64Ctz_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_word32_popcnt();
        RunCallsToExternalReferencesTest::TestExternalReference_ConvertOpWithReturn_u32_u32_Vector_const_i32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(CountPopulation_u32),
            ValueHelper::int32_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6d55_d6d55);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWord32Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                355,
            ),
            __Cr_unique_ptr_6d55_d6d55::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test,
                >::internal_new_d6cef());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWord32Popcnt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Word64 operations are not supported on 32 bit.
        if kSystemPointerSize == 4 {
            return;
        }
        let ref_ = ExternalReference::wasm_word64_popcnt();
        RunCallsToExternalReferencesTest::TestExternalReference_ConvertOpWithReturn_usize_u32_Vector_const_isize(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(CountPopulation_usize),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_096e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWord64Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                361,
            ),
            unique_ptr_096e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test,
                >::internal_new_af2ec());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWord64Popcnt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float64_pow();
        RunCallsToExternalReferencesTest::TestExternalReference_BinOp_f64_Vector_const_f64(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(float64_pow_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_548a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallFloat64Pow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                369,
            ),
            unique_ptr_548a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test>>(
                    TestFactoryImpl::<RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test>::internal_new_ff7fe(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallFloat64Pow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn MachineTypeForCType_isize() -> MachineType { MachineType::Int64() }

pub unsafe fn MachineTypeForCType_i32() -> MachineType { MachineType::Int32() }

pub unsafe fn MachineTypeForCType_f64() -> MachineType { MachineType::Float64() }

pub static machine_type: rt::Global<MachineType> = rt::Global::new(MachineType {
    representation_: machine_representation::kWord64,
    semantic_: machine_semantic::kInt64,
});

pub unsafe fn func_only_int(
    arg0: isize,
    arg1: isize,
    arg2: isize,
    arg3: isize,
    arg4: isize,
    arg5: isize,
    arg6: isize,
    arg7: isize,
    arg8: isize,
    arg9: isize,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1;
    result = result && arg2 == 2;
    result = result && arg3 == 3;
    result = result && arg4 == 4;
    result = result && arg5 == 5;
    result = result && arg6 == 6;
    result = result && arg7 == 7;
    result = result && arg8 == 8;
    result = result && arg9 == 9;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_26d0(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_only_int as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
            rt::Signature::new(10, 0, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_487e(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
            ),
        );
        let ret_ =
            CallHelper::<isize>::Call_isize_isize_8c29(m as *mut CallHelper<isize>, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_281c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithSignatureOnlyInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                503,
            ),
            unique_ptr_281c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test,
                >::internal_new_5cc51());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_only_int_20(
    arg0: isize,
    arg1: isize,
    arg2: isize,
    arg3: isize,
    arg4: isize,
    arg5: isize,
    arg6: isize,
    arg7: isize,
    arg8: isize,
    arg9: isize,
    arg10: isize,
    arg11: isize,
    arg12: isize,
    arg13: isize,
    arg14: isize,
    arg15: isize,
    arg16: isize,
    arg17: isize,
    arg18: isize,
    arg19: isize,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1;
    result = result && arg2 == 2;
    result = result && arg3 == 3;
    result = result && arg4 == 4;
    result = result && arg5 == 5;
    result = result && arg6 == 6;
    result = result && arg7 == 7;
    result = result && arg8 == 8;
    result = result && arg9 == 9;
    result = result && arg10 == 10;
    result = result && arg11 == 11;
    result = result && arg12 == 12;
    result = result && arg13 == 13;
    result = result && arg14 == 14;
    result = result && arg15 == 15;
    result = result && arg16 == 16;
    result = result && arg17 == 17;
    result = result && arg18 == 18;
    result = result && arg19 == 19;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_e840(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_only_int_20
                as unsafe fn(
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                ) -> isize,
            rt::Signature::new(20, 0, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_f750(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 11),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 12),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 13),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 14),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 15),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 16),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 17),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 18),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_isize_isize_be89(
            m as *mut CallHelper<isize>,
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            14,
            15,
            16,
            17,
            18,
            19,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfc1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithSignatureOnlyInt20".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    570,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                570,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                570,
            ),
            unique_ptr_cfc1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test,
                >::internal_new_6f1e9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyInt20_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn test_api_func_simple(arg0: isize, arg1: f64, arg2: isize) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_241b(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            test_api_func_simple as unsafe fn(isize, f64, isize) -> isize,
            rt::Signature::new(3, 0b10, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_c18e(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_isize_f64_isize(m as *mut CallHelper<isize>, 0, 1.5, 2);
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2972);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithMixedSignatureSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_2972::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test,
                >::internal_new_a73fe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureSimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn test_api_func(
    arg0: isize,
    arg1: f64,
    arg2: isize,
    arg3: f64,
    arg4: isize,
    arg5: f64,
    arg6: isize,
    arg7: f64,
    arg8: isize,
    arg9: f64,
    arg10: isize,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2;
    result = result && arg3 == 3.5;
    result = result && arg4 == 4;
    result = result && arg5 == 5.5;
    result = result && arg6 == 6;
    result = result && arg7 == 7.5;
    result = result && arg8 == 8;
    result = result && arg9 == 9.5;
    result = result && arg10 == 10;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_4bf4(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            test_api_func as unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize,
            rt::Signature::new(11, 0b1010101010, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_68f5(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_isize_f64_isize_b2d5(
            m as *mut CallHelper<isize>,
            0,
            1.5,
            2,
            3.5,
            4,
            5.5,
            6,
            7.5,
            8,
            9.5,
            10,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_373e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithMixedSignature".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    630,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                630,
            ),
            unique_ptr_373e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test,
                >::internal_new_cb42c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignature_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_mixed_double_int(
    arg0: f64,
    arg1: f64,
    arg2: f64,
    arg3: f64,
    arg4: f64,
    arg5: f64,
    arg6: f64,
    arg7: f64,
    arg8: f64,
    arg9: f64,
    arg10: isize,
    arg11: isize,
    arg12: isize,
    arg13: isize,
    arg14: isize,
    arg15: isize,
    arg16: isize,
    arg17: isize,
    arg18: isize,
    arg19: isize,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0.5;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2.5;
    result = result && arg3 == 3.5;
    result = result && arg4 == 4.5;
    result = result && arg5 == 5.5;
    result = result && arg6 == 6.5;
    result = result && arg7 == 7.5;
    result = result && arg8 == 8.5;
    result = result && arg9 == 9.5;
    result = result && arg10 == 10;
    result = result && arg11 == 11;
    result = result && arg12 == 12;
    result = result && arg13 == 13;
    result = result && arg14 == 14;
    result = result && arg15 == 15;
    result = result && arg16 == 16;
    result = result && arg17 == 17;
    result = result && arg18 == 18;
    result = result && arg19 == 19;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_e840(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_mixed_double_int
                as unsafe fn(
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                ) -> isize,
            rt::Signature::new(20, 0b1111111111, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_f750(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 11),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 12),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 13),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 14),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 15),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 16),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 17),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 18),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_f64_f64_f64_f64_d162(
            m as *mut CallHelper<isize>,
            0.5,
            1.5,
            2.5,
            3.5,
            4.5,
            5.5,
            6.5,
            7.5,
            8.5,
            9.5,
            10,
            11,
            12,
            13,
            14,
            15,
            16,
            17,
            18,
            19,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3942);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithMixedSignatureDoubleInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    674,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                674,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                674,
            ),
            unique_ptr_3942::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test,
                >::internal_new_3075d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_mixed_double_int_alt(
    arg0: f64,
    arg1: isize,
    arg2: f64,
    arg3: isize,
    arg4: f64,
    arg5: isize,
    arg6: f64,
    arg7: isize,
    arg8: f64,
    arg9: isize,
    arg10: f64,
    arg11: isize,
    arg12: f64,
    arg13: isize,
    arg14: f64,
    arg15: isize,
    arg16: f64,
    arg17: isize,
    arg18: f64,
    arg19: isize,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0.5;
    result = result && arg1 == 1;
    result = result && arg2 == 2.5;
    result = result && arg3 == 3;
    result = result && arg4 == 4.5;
    result = result && arg5 == 5;
    result = result && arg6 == 6.5;
    result = result && arg7 == 7;
    result = result && arg8 == 8.5;
    result = result && arg9 == 9;
    result = result && arg10 == 10.5;
    result = result && arg11 == 11;
    result = result && arg12 == 12.5;
    result = result && arg13 == 13;
    result = result && arg14 == 14.5;
    result = result && arg15 == 15;
    result = result && arg16 == 16.5;
    result = result && arg17 == 17;
    result = result && arg18 == 18.5;
    result = result && arg19 == 19;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_e840(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_mixed_double_int_alt
                as unsafe fn(
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                ) -> isize,
            rt::Signature::new(20, 0b1010101010101010101, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_f750(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 11),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 12),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 13),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 14),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 15),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 16),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 17),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 18),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_f64_isize_f64_42bd(
            m as *mut CallHelper<isize>,
            0.5,
            1,
            2.5,
            3,
            4.5,
            5,
            6.5,
            7,
            8.5,
            9,
            10.5,
            11,
            12.5,
            13,
            14.5,
            15,
            16.5,
            17,
            18.5,
            19,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d98d_2d98d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithMixedSignatureDoubleIntAlt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    718,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                718,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                718,
            ),
            __Cr_unique_ptr_d98d_2d98d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test,
                >::internal_new_c6273());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureDoubleIntAlt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_mixed_int_double(
    arg0: isize,
    arg1: isize,
    arg2: isize,
    arg3: isize,
    arg4: isize,
    arg5: isize,
    arg6: isize,
    arg7: isize,
    arg8: isize,
    arg9: isize,
    arg10: f64,
    arg11: f64,
    arg12: f64,
    arg13: f64,
    arg14: f64,
    arg15: f64,
    arg16: f64,
    arg17: f64,
    arg18: f64,
    arg19: f64,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1;
    result = result && arg2 == 2;
    result = result && arg3 == 3;
    result = result && arg4 == 4;
    result = result && arg5 == 5;
    result = result && arg6 == 6;
    result = result && arg7 == 7;
    result = result && arg8 == 8;
    result = result && arg9 == 9;
    result = result && arg10 == 10.5;
    result = result && arg11 == 11.5;
    result = result && arg12 == 12.5;
    result = result && arg13 == 13.5;
    result = result && arg14 == 14.5;
    result = result && arg15 == 15.5;
    result = result && arg16 == 16.5;
    result = result && arg17 == 17.5;
    result = result && arg18 == 18.5;
    result = result && arg19 == 19.5;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_e840(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_mixed_int_double
                as unsafe fn(
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    isize,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                ) -> isize,
            rt::Signature::new(20, 0b11111111110000000000, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_f750(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 11),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 12),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 13),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 14),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 15),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 16),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 17),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 18),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_isize_isize_4c6a(
            m as *mut CallHelper<isize>,
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10.5,
            11.5,
            12.5,
            13.5,
            14.5,
            15.5,
            16.5,
            17.5,
            18.5,
            19.5,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_850f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithMixedSignatureIntDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                761,
            ),
            unique_ptr_850f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test,
                >::internal_new_eae4f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_mixed_int_double_alt(
    arg0: isize,
    arg1: f64,
    arg2: isize,
    arg3: f64,
    arg4: isize,
    arg5: f64,
    arg6: isize,
    arg7: f64,
    arg8: isize,
    arg9: f64,
    arg10: isize,
    arg11: f64,
    arg12: isize,
    arg13: f64,
    arg14: isize,
    arg15: f64,
    arg16: isize,
    arg17: f64,
    arg18: isize,
    arg19: f64,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2;
    result = result && arg3 == 3.5;
    result = result && arg4 == 4;
    result = result && arg5 == 5.5;
    result = result && arg6 == 6;
    result = result && arg7 == 7.5;
    result = result && arg8 == 8;
    result = result && arg9 == 9.5;
    result = result && arg10 == 10;
    result = result && arg11 == 11.5;
    result = result && arg12 == 12;
    result = result && arg13 == 13.5;
    result = result && arg14 == 14;
    result = result && arg15 == 15.5;
    result = result && arg16 == 16;
    result = result && arg17 == 17.5;
    result = result && arg18 == 18;
    result = result && arg19 == 19.5;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_e840(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_isize(),
            MachineTypeForCType_f64(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_mixed_int_double_alt
                as unsafe fn(
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                    isize,
                    f64,
                ) -> isize,
            rt::Signature::new(20, 0b10101010101010101010, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_f750(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 11),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 12),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 13),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 14),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 15),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 16),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 17),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_isize(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 18),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_isize_f64_isize_32b8(
            m as *mut CallHelper<isize>,
            0,
            1.5,
            2,
            3.5,
            4,
            5.5,
            6,
            7.5,
            8,
            9.5,
            10,
            11.5,
            12,
            13.5,
            14,
            15.5,
            16,
            17.5,
            18,
            19.5,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7206);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithMixedSignatureIntDoubleAlt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    805,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                805,
            ),
            unique_ptr_7206::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test,
                >::internal_new_755c1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithMixedSignatureIntDoubleAlt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_only_double(
    arg0: f64,
    arg1: f64,
    arg2: f64,
    arg3: f64,
    arg4: f64,
    arg5: f64,
    arg6: f64,
    arg7: f64,
    arg8: f64,
    arg9: f64,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0.5;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2.5;
    result = result && arg3 == 3.5;
    result = result && arg4 == 4.5;
    result = result && arg5 == 5.5;
    result = result && arg6 == 6.5;
    result = result && arg7 == 7.5;
    result = result && arg8 == 8.5;
    result = result && arg9 == 9.5;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_26d0(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_only_double as unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64) -> isize,
            rt::Signature::new(10, 0b1111111111, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_487e(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_f64_f64_f64_f64_94af(
            m as *mut CallHelper<isize>,
            0.5,
            1.5,
            2.5,
            3.5,
            4.5,
            5.5,
            6.5,
            7.5,
            8.5,
            9.5,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3e98_d3e98);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithSignatureOnlyDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    837,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                837,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                837,
            ),
            __Cr_unique_ptr_3e98_d3e98::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test,
                >::internal_new_90291());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}

pub unsafe fn func_only_double_20(
    arg0: f64,
    arg1: f64,
    arg2: f64,
    arg3: f64,
    arg4: f64,
    arg5: f64,
    arg6: f64,
    arg7: f64,
    arg8: f64,
    arg9: f64,
    arg10: f64,
    arg11: f64,
    arg12: f64,
    arg13: f64,
    arg14: f64,
    arg15: f64,
    arg16: f64,
    arg17: f64,
    arg18: f64,
    arg19: f64,
) -> isize {
    let mut result = true;
    result = result && arg0 == 0.5;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2.5;
    result = result && arg3 == 3.5;
    result = result && arg4 == 4.5;
    result = result && arg5 == 5.5;
    result = result && arg6 == 6.5;
    result = result && arg7 == 7.5;
    result = result && arg8 == 8.5;
    result = result && arg9 == 9.5;
    result = result && arg10 == 10.5;
    result = result && arg11 == 11.5;
    result = result && arg12 == 12.5;
    result = result && arg13 == 13.5;
    result = result && arg14 == 14.5;
    result = result && arg15 == 15.5;
    result = result && arg16 == 16.5;
    result = result && arg17 == 17.5;
    result = result && arg18 == 18.5;
    result = result && arg19 == 19.5;
    rt::check!(result, V8_Fatal, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test {
    pub base: RunCallsToExternalReferencesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_vtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test),
    pub SetUp: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test),
    pub TearDown: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test),
    pub TestBody: unsafe fn(*mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test),
    pub Setup: unsafe fn(
        *mut RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_vtable {
        destroy: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test::dtor,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunCallsToExternalReferencesTest::ctor(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_isize);
        RawMachineAssemblerTester_isize::ctor_MachineType_e840(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
            MachineTypeForCType_f64(),
        );
        let _m = rt::guard(m);
        let func_address: usize = rt::fn_address_with(
            func_only_double_20
                as unsafe fn(
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                    f64,
                ) -> isize,
            rt::Signature::new(20, 0b11111111111111111111, false),
        );
        let func_type = ExternalReference::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::Create_ApiFunction_ptr(&raw mut func, func_type);
        let function = RawMachineAssembler::ExternalConstant(&raw mut (*m).base_RawMachineAssembler, ref_);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::CallCFunction_f750(
                &raw mut (*m).base_RawMachineAssembler,
                function,
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(*machine_type.p()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 3),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 4),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 5),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 6),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 7),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 8),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 9),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 10),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 11),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 12),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 13),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 14),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 15),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 16),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 17),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 18),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, *mut Node>(
                    MachineTypeForCType_f64(),
                    RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::Call_f64_f64_f64_f64_7f9d(
            m as *mut CallHelper<isize>,
            0.5,
            1.5,
            2.5,
            3.5,
            4.5,
            5.5,
            6.5,
            7.5,
            8.5,
            9.5,
            10.5,
            11.5,
            12.5,
            13.5,
            14.5,
            15.5,
            16.5,
            17.5,
            18.5,
            19.5,
        );
        let _cmp = CmpEQImpl_isize_i32(ret_, 42);
        rt::check!(_cmp, V8_Fatal, c"ret == 42");
    }
}

pub static RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_test_info_() {
    *RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a65);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunCallsToExternalReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunCallWithSignatureOnlyDouble20".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    881,
                );
                t_2.live()
            },
            GetTypeId_RunCallsToExternalReferencesTest(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                881,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                881,
            ),
            unique_ptr_8a65::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test>,
                >(TestFactoryImpl::<
                    RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test,
                >::internal_new_59d78());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTest_RunCallWithSignatureOnlyDouble20_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RunCallsToExternalReferencesTest::dtor(this as *mut RunCallsToExternalReferencesTest);
    }
}
