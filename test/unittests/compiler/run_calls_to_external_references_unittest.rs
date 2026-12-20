// Copyright 2014 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/run-calls-to-external-references-unittest.cc

use crate::lib::math;
use crate::lib::initializer_list::InitializerListMachineType;
use crate::lib::memory::{
    UniquePtrRunCallsToExternalReferencesTestRunCallF32CeilTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF32FloorTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF32TruncTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF64CeilTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF64FloorTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallF64TruncTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToInt64Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToUint64Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallFloat64PowTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToInt64Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToUint64Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat32Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat64Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat32Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat64Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test,
    UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWord32CtzTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWord32PopcntTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWord64CtzTest,
    UniquePtrRunCallsToExternalReferencesTestRunCallWord64PopcntTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::utility::{make_pair, pair};
use crate::src::api::api::ApiFunction;
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::logging::{CmpEqImpl, check, check_eq, check_eq_2, v8_fatal};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::copies::base::bits::{count_population_u32, count_population_usize, count_trailing_zeros_u32};
use crate::src::copies::base::logging::cmp_eq_impl_i32;
use crate::src::wasm::wasm_external_refs::{
    f32_ceil_wrapper, f32_floor_wrapper, f32_nearest_int_wrapper, f32_trunc_wrapper, f64_ceil_wrapper,
    f64_floor_wrapper, f64_nearest_int_wrapper, f64_trunc_wrapper, float32_to_int64_wrapper, float32_to_uint64_wrapper,
    float64_pow_wrapper, float64_to_int64_wrapper, float64_to_uint64_wrapper, int64_to_float32_wrapper,
    int64_to_float64_wrapper, uint64_to_float32_wrapper, uint64_to_float64_wrapper,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, RawMachineAssemblerTesterVtable,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_calls_to_external_references_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub trait Isnan: Sized {
    unsafe fn isnan(value: Self) -> bool;
}

pub unsafe fn isnan(value: f32) -> bool { math::isnan(value) }

impl Isnan for f32 {
    #[inline(always)]
    unsafe fn isnan(value: Self) -> bool { isnan(value) }
}

pub unsafe fn isnan_f64(value: f64) -> bool { math::isnan_f64(value) }

impl Isnan for f64 {
    #[inline(always)]
    unsafe fn isnan(value: Self) -> bool { isnan_f64(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl RunCallsToExternalReferencesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op<InType: Copy, OutType: Copy>(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: ConstVector<InType>,
    ) where
        OutType: CmpEqImpl<OutType>,
    {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base.base_raw_machine_assembler, ref_);
        RawMachineAssembler::call_c_function_machine_type_optional(
            &raw mut (*m).base.base_raw_machine_assembler,
            function,
            optional::<MachineType>::from_v(MachineType::Pointer()),
            make_pair::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::return_i32(
            m,
            RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 4356),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value::<InType>(buffer_addr, input);
            check_eq!(4356, BufferedRawMachineAssemblerTester::<i32>::call_i32(m), c"4356 == m.Call()");
            let output = read_unaligned_value::<OutType>(buffer_addr);
            write_unaligned_value::<InType>(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<OutType>(buffer_addr);
            let _cmp = <OutType as CmpEqImpl<OutType>>::cmp_eq_impl(expected_output, output);
            rt::check!(_cmp, v8_fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_output_and_return<InType: Copy, OutType: Copy>(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> i32>,
        inputs: ConstVector<InType>,
    ) where
        OutType: CmpEqImpl<OutType>,
    {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base.base_raw_machine_assembler, ref_);
        BufferedRawMachineAssemblerTester::<i32>::return_i32(
            m,
            RawMachineAssembler::call_c_function_machine_type_optional(
                &raw mut (*m).base.base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v(MachineType::Int32()),
                make_pair::<MachineType, *mut Node>(
                    MachineType::Pointer(),
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*m).base.base_raw_machine_assembler,
                        &raw mut buffer as *mut rt::c_void,
                    ),
                ),
            ),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value::<InType>(buffer_addr, input);
            let ret_ = BufferedRawMachineAssemblerTester::<i32>::call_i32(m);
            let output = read_unaligned_value::<OutType>(buffer_addr);
            write_unaligned_value::<InType>(buffer_addr, input);
            let expected_ret: i32 = rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<OutType>(buffer_addr);
            check_eq!(expected_ret, ret_, c"expected_ret == ret");
            let _cmp = <OutType as CmpEqImpl<OutType>>::cmp_eq_impl(expected_output, output);
            rt::check!(_cmp, v8_fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_un_op<Type: Copy, const N: usize>(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: ConstVector<Type>,
    ) where
        Type: Isnan + CmpEqImpl<Type>,
    {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let mut buffer: [u8; N] = [0; N];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base.base_raw_machine_assembler, ref_);
        RawMachineAssembler::call_c_function_machine_type_optional(
            &raw mut (*m).base.base_raw_machine_assembler,
            function,
            optional::<MachineType>::from_v(MachineType::Int32()),
            make_pair::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::return_i32(
            m,
            RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 4356),
        );
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value::<Type>(buffer_addr, input);
            check_eq!(4356, BufferedRawMachineAssemblerTester::<i32>::call_i32(m), c"4356 == m.Call()");
            let output = read_unaligned_value::<Type>(buffer_addr);
            write_unaligned_value::<Type>(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<Type>(buffer_addr);
            if <Type as Isnan>::isnan(expected_output) && <Type as Isnan>::isnan(output) {
                continue;
            }
            let _cmp = <Type as CmpEqImpl<Type>>::cmp_eq_impl(expected_output, output);
            rt::check!(_cmp, v8_fatal, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_return_u32(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(u32) -> u32>,
        inputs: ConstVector<i32>,
    ) {
        let input_type = MachineType::Uint32();
        rt::object!(m = BufferedRawMachineAssemblerTester::<u32>::construct_machine_type_zone(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), input_type));
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base.base_raw_machine_assembler, ref_);
        BufferedRawMachineAssemblerTester::<u32>::return_u32(
            m,
            RawMachineAssembler::call_c_function_with_args(
                &raw mut (*m).base.base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v(MachineType::Int32()),
                InitializerListMachineType {
                    __begin: &[pair::<MachineType, *mut Node>::with_u1(
                        input_type,
                        BufferedRawMachineAssemblerTester::<u32>::parameter(m, 0),
                    )] as *const [pair<MachineType, *mut Node>; 1]
                        as *const pair<MachineType, *mut Node>,
                    __size: 1,
                },
            ),
        );
        for at_1 in rt::each(inputs.begin(), inputs.end()) {
            let input = *at_1 as u32;
            let ret_ = BufferedRawMachineAssemblerTester::<u32>::call::<u32>(m, input);
            let expected_ret: u32 = rt::known(wrapper)(input);
            check_eq_2!(expected_ret, ret_, c"expected_ret == ret");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_return_usize(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> u32>,
        inputs: ConstVector<isize>,
    ) {
        let input_type = MachineType::Uint64();
        rt::object!(m = BufferedRawMachineAssemblerTester::<u32>::construct_machine_type_zone(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), input_type));
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base.base_raw_machine_assembler, ref_);
        BufferedRawMachineAssemblerTester::<u32>::return_u32(
            m,
            RawMachineAssembler::call_c_function_with_args(
                &raw mut (*m).base.base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v(MachineType::Int32()),
                InitializerListMachineType {
                    __begin: &[pair::<MachineType, *mut Node>::with_u1(
                        input_type,
                        BufferedRawMachineAssemblerTester::<u32>::parameter(m, 0),
                    )] as *const [pair<MachineType, *mut Node>; 1]
                        as *const pair<MachineType, *mut Node>,
                    __size: 1,
                },
            ),
        );
        for at_1 in rt::each(inputs.begin(), inputs.end()) {
            let input = *at_1 as usize;
            let ret_ = BufferedRawMachineAssemblerTester::<u32>::call::<usize>(m, input);
            let expected_ret: u32 = rt::known(wrapper)(input);
            check_eq_2!(expected_ret, ret_, c"expected_ret == ret");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_bin_op(
        this: *mut Self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: ConstVector<f64>,
    ) {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let mut buffer: [u8; 16] = [0; 16];
        let buffer_addr = &raw mut buffer as *mut u8 as usize;
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base.base_raw_machine_assembler, ref_);
        RawMachineAssembler::call_c_function_machine_type_optional(
            &raw mut (*m).base.base_raw_machine_assembler,
            function,
            optional::<MachineType>::from_v(MachineType::Int32()),
            make_pair::<MachineType, *mut Node>(
                MachineType::Pointer(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut buffer as *mut rt::c_void,
                ),
            ),
        );
        BufferedRawMachineAssemblerTester::<i32>::return_i32(
            m,
            RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 4356),
        );
        for input1 in rt::values(inputs.begin(), inputs.end()) {
            for input2 in rt::values(inputs.begin(), inputs.end()) {
                write_unaligned_value::<f64>(buffer_addr, input1);
                write_unaligned_value::<f64>(buffer_addr.wrapping_add(size_of::<f64>()), input2);
                check_eq!(4356, BufferedRawMachineAssemblerTester::<i32>::call_i32(m), c"4356 == m.Call()");
                let output = read_unaligned_value::<f64>(buffer_addr);
                write_unaligned_value::<f64>(buffer_addr, input1);
                write_unaligned_value::<f64>(buffer_addr.wrapping_add(size_of::<f64>()), input2);
                rt::known(wrapper)(buffer_addr);
                let expected_output = read_unaligned_value::<f64>(buffer_addr);
                if isnan_f64(expected_output) && isnan_f64(output) {
                    continue;
                }
                let _cmp = cmp_eq_impl_f64(expected_output, output);
                rt::check!(_cmp, v8_fatal, c"expected_output == output");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTest),
    pub setup: unsafe fn(*mut RunCallsToExternalReferencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestVtable {
        destroy: RunCallsToExternalReferencesTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32TruncTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF32TruncTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_trunc();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f32, 4>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_trunc_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF32TruncTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF32Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF32TruncTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF32TruncTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF32TruncTest>::new_run_calls_to_external_references_test_run_call_f32_trunc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF32TruncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_TRUNC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32TruncTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32TruncTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32TruncTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32TruncTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32TruncTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32TruncTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32TruncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_TRUNC_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF32TruncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32TruncTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF32TruncTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF32TruncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF32TruncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32FloorTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF32FloorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_floor();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f32, 4>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_floor_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f32_floor_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF32FloorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF32Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF32FloorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF32FloorTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF32FloorTest>::new_run_calls_to_external_references_test_run_call_f32_floor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF32FloorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32FloorTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32FloorTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32FloorTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32FloorTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32FloorTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32FloorTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32FloorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF32FloorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32FloorTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF32FloorTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF32FloorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF32FloorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32CeilTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF32CeilTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_ceil();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f32, 4>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_ceil_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f32_ceil_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF32CeilTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF32Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                231,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF32CeilTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF32CeilTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF32CeilTest>::new_run_calls_to_external_references_test_run_call_f32_ceil_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF32CeilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32CeilTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32CeilTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32CeilTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32CeilTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32CeilTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32CeilTest),
    pub setup: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32CeilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF32CeilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32CeilTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF32CeilTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF32CeilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF32CeilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f32_nearest_int();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f32, 4>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f32_nearest_int_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f32_round_ties_even_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF32RoundTiesEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest>::new_run_calls_to_external_references_test_run_call_f32_round_ties_even_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64TruncTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF64TruncTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_trunc();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f64, 8>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_trunc_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_trunc_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF64TruncTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF64Trunc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF64TruncTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF64TruncTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF64TruncTest>::new_run_calls_to_external_references_test_run_call_f64_trunc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF64TruncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64TruncTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64TruncTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64TruncTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64TruncTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64TruncTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64TruncTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64TruncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF64TruncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64TruncTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF64TruncTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF64TruncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF64TruncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64FloorTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF64FloorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_floor();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f64, 8>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_floor_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_floor_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF64FloorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF64Floor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF64FloorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF64FloorTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF64FloorTest>::new_run_calls_to_external_references_test_run_call_f64_floor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF64FloorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64FloorTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64FloorTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64FloorTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64FloorTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64FloorTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64FloorTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64FloorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF64FloorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64FloorTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF64FloorTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF64FloorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF64FloorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64CeilTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF64CeilTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_ceil();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f64, 8>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_ceil_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_ceil_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF64CeilTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF64Ceil".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                255,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF64CeilTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF64CeilTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF64CeilTest>::new_run_calls_to_external_references_test_run_call_f64_ceil_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF64CeilTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64CeilTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64CeilTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64CeilTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64CeilTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64CeilTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64CeilTest),
    pub setup: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64CeilTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF64CeilTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64CeilTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF64CeilTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF64CeilTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF64CeilTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_f64_nearest_int();
        RunCallsToExternalReferencesTest::test_external_reference_un_op::<f64, 8>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(f64_nearest_int_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_round_ties_even_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallF64RoundTiesEven".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest>::new_run_calls_to_external_references_test_run_call_f64_round_ties_even_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_int64_to_float32();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op::<isize, f32>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(int64_to_float32_wrapper),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_int64_to_float32_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat32Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallInt64ToFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat32Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test,
                >::new_run_calls_to_external_references_test_run_call_int64_to_float32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallInt64ToFloat32TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallInt64ToFloat32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallInt64ToFloat32TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_uint64_to_float32();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op::<usize, f32>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(uint64_to_float32_wrapper),
            ValueHelper::uint64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_uint64_to_float32_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat32Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallUint64ToFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                273,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat32Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test,
                >::new_run_calls_to_external_references_test_run_call_uint64_to_float32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallUint64ToFloat32TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallUint64ToFloat32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallUint64ToFloat32TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_int64_to_float64();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op::<isize, f64>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(int64_to_float64_wrapper),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_int64_to_float64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallInt64ToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                279,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test,
                >::new_run_calls_to_external_references_test_run_call_int64_to_float64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallInt64ToFloat64TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallInt64ToFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallInt64ToFloat64TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_uint64_to_float64();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op::<usize, f64>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(uint64_to_float64_wrapper),
            ValueHelper::uint64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_uint64_to_float64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallUint64ToFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                285,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test,
                >::new_run_calls_to_external_references_test_run_call_uint64_to_float64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallUint64ToFloat64TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallUint64ToFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallUint64ToFloat64TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float32_to_int64();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_output_and_return::<f32, isize>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(float32_to_int64_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float32_to_int64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToInt64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallFloat32ToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToInt64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test,
                >::new_run_calls_to_external_references_test_run_call_float32_to_int64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat32ToInt64TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallFloat32ToInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat32ToInt64TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float32_to_uint64();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_output_and_return::<f32, usize>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(float32_to_uint64_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float32_to_uint64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToUint64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallFloat32ToUint64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                297,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToUint64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test,
                >::new_run_calls_to_external_references_test_run_call_float32_to_uint64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat32ToUint64TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallFloat32ToUint64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat32ToUint64TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float64_to_int64();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_output_and_return::<f64, isize>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(float64_to_int64_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float64_to_int64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToInt64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallFloat64ToInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToInt64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test,
                >::new_run_calls_to_external_references_test_run_call_float64_to_int64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64ToInt64TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallFloat64ToInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat64ToInt64TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float64_to_uint64();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_output_and_return::<f64, usize>(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(float64_to_uint64_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float64_to_uint64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToUint64Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallFloat64ToUint64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                309,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToUint64Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test>,
                >(TestFactoryImplVtable::<
                    RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test,
                >::new_run_calls_to_external_references_test_run_call_float64_to_uint64_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64ToUint64TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallFloat64ToUint64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat64ToUint64TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord32CtzTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWord32CtzTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_word32_ctz();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_return_u32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(count_trailing_zeros_u32),
            ValueHelper::int32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word32_ctz_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWord32CtzTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWord32Ctz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                341,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                341,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWord32CtzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWord32CtzTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWord32CtzTest>::new_run_calls_to_external_references_test_run_call_word32_ctz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWord32CtzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord32CtzTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32CtzTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32CtzTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32CtzTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32CtzTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32CtzTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32CtzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWord32CtzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord32CtzTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWord32CtzTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWord32CtzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWord32CtzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord64CtzTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWord64CtzTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Word64 operations are not supported on 32 bit.
        if SYSTEM_POINTER_SIZE == 4 {
            return;
        }
        let ref_ = ExternalReference::wasm_word64_ctz();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_return_usize(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(count_trailing_zeros),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word64_ctz_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWord64CtzTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWord64Ctz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                347,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWord64CtzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWord64CtzTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWord64CtzTest>::new_run_calls_to_external_references_test_run_call_word64_ctz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWord64CtzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord64CtzTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64CtzTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64CtzTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64CtzTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64CtzTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64CtzTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64CtzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWord64CtzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord64CtzTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWord64CtzTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWord64CtzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWord64CtzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord32PopcntTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWord32PopcntTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_word32_popcnt();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_return_u32(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(count_population_u32),
            ValueHelper::int32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word32_popcnt_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWord32PopcntTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWord32Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                355,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWord32PopcntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWord32PopcntTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWord32PopcntTest>::new_run_calls_to_external_references_test_run_call_word32_popcnt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWord32PopcntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord32PopcntTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32PopcntTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32PopcntTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32PopcntTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32PopcntTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32PopcntTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord32PopcntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWord32PopcntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord32PopcntTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWord32PopcntTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWord32PopcntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWord32PopcntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord64PopcntTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWord64PopcntTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Word64 operations are not supported on 32 bit.
        if SYSTEM_POINTER_SIZE == 4 {
            return;
        }
        let ref_ = ExternalReference::wasm_word64_popcnt();
        RunCallsToExternalReferencesTest::test_external_reference_convert_op_with_return_usize(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(count_population_usize),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word64_popcnt_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWord64PopcntTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWord64Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWord64PopcntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWord64PopcntTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWord64PopcntTest>::new_run_calls_to_external_references_test_run_call_word64_popcnt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWord64PopcntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord64PopcntTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64PopcntTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64PopcntTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64PopcntTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64PopcntTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64PopcntTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWord64PopcntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWord64PopcntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord64PopcntTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWord64PopcntTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWord64PopcntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWord64PopcntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64PowTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallFloat64PowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ref_ = ExternalReference::wasm_float64_pow();
        RunCallsToExternalReferencesTest::test_external_reference_bin_op(
            this as *mut RunCallsToExternalReferencesTest,
            ref_,
            Some(float64_pow_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float64_pow_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallFloat64PowTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallFloat64Pow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallFloat64PowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallFloat64PowTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallFloat64PowTest>::new_run_calls_to_external_references_test_run_call_float64_pow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat64PowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64PowTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64PowTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64PowTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64PowTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64PowTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64PowTest),
    pub setup:
        unsafe fn(*mut RunCallsToExternalReferencesTestRunCallFloat64PowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallFloat64PowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat64PowTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallFloat64PowTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallFloat64PowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallFloat64PowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn machine_type_for_c_type() -> MachineType { MachineType::Int64() }

pub unsafe fn machine_type_for_c_type_i32() -> MachineType { MachineType::Int32() }

pub unsafe fn machine_type_for_c_type_f64() -> MachineType { MachineType::Float64() }

pub static MACHINE_TYPE: rt::Global<MachineType> =
    rt::Global::new(MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 });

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type_3(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type()));
        let func_address: usize = rt::fn_address_with(
            func_only_int as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
            rt::Signature::new(10, 0, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_optional(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
            ),
        );
        let ret_ =
            CallHelper::<isize>::call_7::<isize, isize>(m as *mut CallHelper<isize>, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_int_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithSignatureOnlyInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                503,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest>::new_run_calls_to_external_references_test_run_call_with_signature_only_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type()));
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
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 11),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 12),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 13),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 14),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 15),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 16),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 17),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 18),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_6::<isize, isize, isize, isize>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_int20_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithSignatureOnlyInt20".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                570,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                570,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test>::new_run_calls_to_external_references_test_run_call_with_signature_only_int20_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_api_func_simple(arg0: isize, arg1: f64, arg2: isize) -> isize {
    let mut result = true;
    result = result && arg0 == 0;
    result = result && arg1 == 1.5;
    result = result && arg2 == 2;
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type_4(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type()));
        let func_address: usize = rt::fn_address_with(
            test_api_func_simple as unsafe fn(isize, f64, isize) -> isize,
            rt::Signature::new(3, 0b10, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_isize(m as *mut CallHelper<isize>, 0, 1.5, 2);
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_simple_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithMixedSignatureSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                598,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type_2(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type()));
        let func_address: usize = rt::fn_address_with(
            test_api_func as unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize,
            rt::Signature::new(11, 0b1010101010, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_node(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
            ),
        );
        let ret_ =
            CallHelper::<isize>::call_f64(m as *mut CallHelper<isize>, 0, 1.5, 2, 3.5, 4, 5.5, 6, 7.5, 8, 9.5, 10);
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithMixedSignature".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                630,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                630,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type()));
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
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 11),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 12),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 13),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 14),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 15),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 16),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 17),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 18),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_6::<f64, f64, isize, isize>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithMixedSignatureDoubleInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                674,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                674,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type()));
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
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 11),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 12),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 13),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 14),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 15),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 16),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 17),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 18),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_6::<f64, isize, f64, isize>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_alt_test_test_info()
{
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithMixedSignatureDoubleIntAlt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                718,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                718,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest,
                        >::new_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_alt_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_VTABLE: rt::Const<
    (rt::VTable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64()));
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
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 11),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 12),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 13),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 14),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 15),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 16),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 17),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 18),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_6::<isize, isize, f64, f64>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithMixedSignatureIntDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                761,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64(), machine_type_for_c_type(), machine_type_for_c_type_f64()));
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
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 11),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 12),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 13),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 14),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 15),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 16),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 17),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 18),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_6::<isize, f64, isize, f64>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_alt_test_test_info()
{
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithMixedSignatureIntDoubleAlt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                805,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                805,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest,
                        >::new_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_alt_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_VTABLE: rt::Const<
    (rt::VTable<RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type_3(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64()));
        let func_address: usize = rt::fn_address_with(
            func_only_double as unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64) -> isize,
            rt::Signature::new(10, 0b1111111111, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_optional(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_7::<f64, f64>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_double_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithSignatureOnlyDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                837,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                837,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest>::new_run_calls_to_external_references_test_run_call_with_signature_only_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    check!(result, c"result");
    42
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test {
    pub base: RunCallsToExternalReferencesTest,
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = RawMachineAssemblerTesterVtable::<isize>::construct_machine_type_machine_type_machine_type(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64(), machine_type_for_c_type_f64()));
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
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(&raw mut func, func_type);
        let function = RawMachineAssembler::external_constant(&raw mut (*m).base_raw_machine_assembler, ref_);
        RawMachineAssembler::return_(
            &raw mut (*m).base_raw_machine_assembler,
            RawMachineAssembler::call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
                &raw mut (*m).base_raw_machine_assembler,
                function,
                optional::<MachineType>::from_v_ref(*MACHINE_TYPE.p()),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 0),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 1),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 2),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 3),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 4),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 5),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 6),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 7),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 8),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 9),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 10),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 11),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 12),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 13),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 14),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 15),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 16),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 17),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 18),
                ),
                make_pair::<MachineType, *mut Node>(
                    machine_type_for_c_type_f64(),
                    RawMachineAssembler::parameter(&raw mut (*m).base_raw_machine_assembler, 19),
                ),
            ),
        );
        let ret_ = CallHelper::<isize>::call_6::<f64, f64, f64, f64>(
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
        let _cmp = cmp_eq_impl_i32(ret_, 42);
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_double20_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunCallsToExternalReferencesTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunCallWithSignatureOnlyDouble20".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_run_calls_to_external_references_test(),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                881,
            ),
            SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".as_ptr(),
                881,
            ),
            UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test>>(TestFactoryImplVtable::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test>::new_run_calls_to_external_references_test_run_call_with_signature_only_double20_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunCallsToExternalReferencesTest::construct(this as *mut RunCallsToExternalReferencesTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunCallsToExternalReferencesTest::destroy(this as *mut RunCallsToExternalReferencesTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20TestVtable {
    pub destroy: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test),
    pub delete: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test),
    pub set_up: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test),
    pub tear_down: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test),
    pub test_body: unsafe fn(*mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test),
    pub setup: unsafe fn(
        *mut RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_VTABLE: rt::Const<(
    rt::VTable<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20TestVtable {
        destroy: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test::destroy,
        delete: |p0| unsafe {
            RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
