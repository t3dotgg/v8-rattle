// Copyright 2014 the V8 project authors. All rights reserved. Use of this
// source code is governed by a BSD-style license that can be found in the
// LICENSE file.
//
// From test/unittests/compiler/run-calls-to-external-references-unittest.cc

use std::ptr;
use crate::lib::math;
use crate::lib::initializer_list::initializer_list;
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
use crate::lib::optional::optional_3;
use crate::lib::string::string;
use crate::lib::utility::{make_pair, pair};
use crate::src::api::api::ApiFunction;
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::vector::Vector;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::copies::base::bits::{count_population_u32, count_population_usize, count_trailing_zeros_u32};
use crate::src::wasm::wasm_external_refs::{
    f32_ceil_wrapper, f32_floor_wrapper, f32_nearest_int_wrapper, f32_trunc_wrapper, f64_ceil_wrapper,
    f64_floor_wrapper, f64_nearest_int_wrapper, f64_trunc_wrapper, float32_to_int64_wrapper, float32_to_uint64_wrapper,
    float64_pow_wrapper, float64_to_int64_wrapper, float64_to_uint64_wrapper, int64_to_float32_wrapper,
    int64_to_float64_wrapper, uint64_to_float32_wrapper, uint64_to_float64_wrapper,
};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::codegen_tester::{BufferedRawMachineAssemblerTester, RawMachineAssemblerTester};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_calls_to_external_references_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn isnan(value: f32) -> bool { math::isnan(value) }

pub unsafe fn isnan_f64(value: f64) -> bool { math::isnan_f64(value) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(RunCallsToExternalReferencesTest, base: TestWithIsolateAndZone);

impl RunCallsToExternalReferencesTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op<InType: Copy>(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: Vector<InType>,
    ) {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct(self.i_isolate(), self.zone()));
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Pointer()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        );
        m.return_i32(m.base_raw_machine_assembler.int32_constant(4356));
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value(buffer_addr, input);
            check_eq!(4356, m.call_i32(), c"4356 == m.Call()");
            let output = read_unaligned_value::<f64>(buffer_addr);
            write_unaligned_value(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<f64>(buffer_addr);
            check_eq!(expected_output, output, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_f32<InType: Copy>(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: Vector<InType>,
    ) {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct(self.i_isolate(), self.zone()));
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Pointer()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        );
        m.return_i32(m.base_raw_machine_assembler.int32_constant(4356));
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value(buffer_addr, input);
            check_eq!(4356, m.call_i32(), c"4356 == m.Call()");
            let output = read_unaligned_value::<f32>(buffer_addr);
            write_unaligned_value(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<f32>(buffer_addr);
            check_eq!(expected_output, output, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_output_and_return<InType: Copy>(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> i32>,
        inputs: Vector<InType>,
    ) {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct(self.i_isolate(), self.zone()));
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.return_i32(m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        ));
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value(buffer_addr, input);
            let ret_ = m.call_i32();
            let output = read_unaligned_value::<isize>(buffer_addr);
            write_unaligned_value(buffer_addr, input);
            let expected_ret: i32 = rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<isize>(buffer_addr);
            check_eq!(expected_ret, ret_, c"expected_ret == ret");
            check_eq!(expected_output, output, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_output_and_return_usize<InType: Copy>(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> i32>,
        inputs: Vector<InType>,
    ) {
        rt::object!(m = BufferedRawMachineAssemblerTester::<i32>::construct(self.i_isolate(), self.zone()));
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.return_i32(m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        ));
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value(buffer_addr, input);
            let ret_ = m.call_i32();
            let output = read_unaligned_value::<usize>(buffer_addr);
            write_unaligned_value(buffer_addr, input);
            let expected_ret: i32 = rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<usize>(buffer_addr);
            check_eq!(expected_ret, ret_, c"expected_ret == ret");
            check_eq!(expected_output, output, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_return_u32(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(u32) -> u32>,
        inputs: Vector<i32>,
    ) {
        let input_type = MachineType::Uint32();
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                input_type
            )
        );
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.return_u32(m.base_raw_machine_assembler.call_c_function_with_args(
            function,
            optional_3::from_value(MachineType::Int32()),
            initializer_list::of(&[pair::with_u1(input_type, m.parameter(0))]),
        ));
        for at_1 in rt::each(inputs.begin(), inputs.end()) {
            let input = *at_1 as u32;
            let ret_ = m.call(input);
            let expected_ret: u32 = rt::known(wrapper)(input);
            check_eq!(expected_ret, ret_, c"expected_ret == ret");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_convert_op_with_return_usize(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize) -> u32>,
        inputs: Vector<isize>,
    ) {
        let input_type = MachineType::Uint64();
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                input_type
            )
        );
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.return_u32(m.base_raw_machine_assembler.call_c_function_with_args(
            function,
            optional_3::from_value(MachineType::Int32()),
            initializer_list::of(&[pair::with_u1(input_type, m.parameter(0))]),
        ));
        for at_1 in rt::each(inputs.begin(), inputs.end()) {
            let input = *at_1 as usize;
            let ret_ = m.call(input);
            let expected_ret: u32 = rt::known(wrapper)(input);
            check_eq!(expected_ret, ret_, c"expected_ret == ret");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_un_op_f64(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: Vector<f64>,
    ) {
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        let mut buffer: [u8; 8] = [0; 8];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        );
        m.return_i32(m.base_raw_machine_assembler.int32_constant(4356));
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value(buffer_addr, input);
            check_eq!(4356, m.call_i32(), c"4356 == m.Call()");
            let output = read_unaligned_value::<f64>(buffer_addr);
            write_unaligned_value(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<f64>(buffer_addr);
            if isnan_f64(expected_output) && isnan_f64(output) {
                continue;
            }
            check_eq!(expected_output, output, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_un_op_f32(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: Vector<f32>,
    ) {
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        let mut buffer: [u8; 4] = [0; 4];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        );
        m.return_i32(m.base_raw_machine_assembler.int32_constant(4356));
        for input in rt::values(inputs.begin(), inputs.end()) {
            write_unaligned_value(buffer_addr, input);
            check_eq!(4356, m.call_i32(), c"4356 == m.Call()");
            let output = read_unaligned_value::<f32>(buffer_addr);
            write_unaligned_value(buffer_addr, input);
            rt::known(wrapper)(buffer_addr);
            let expected_output = read_unaligned_value::<f32>(buffer_addr);
            if isnan(expected_output) && isnan(output) {
                continue;
            }
            check_eq!(expected_output, output, c"expected_output == output");
        }
    }

    #[inline]
    pub unsafe fn test_external_reference_bin_op(
        &self,
        ref_: ExternalReference,
        wrapper: Option<unsafe fn(usize)>,
        inputs: Vector<f64>,
    ) {
        rt::object!(
            m = BufferedRawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        let mut buffer: [u8; 16] = [0; 16];
        let buffer_addr = buffer.p().cast::<u8>().raw() as usize;
        let function = m.base_raw_machine_assembler.external_constant(ref_);
        m.base_raw_machine_assembler.call_c_function_with_carg(
            function,
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                MachineType::Pointer(),
                m.base_raw_machine_assembler.pointer_constant(buffer.p().cast()),
            ),
        );
        m.return_i32(m.base_raw_machine_assembler.int32_constant(4356));
        for input1 in rt::values(inputs.begin(), inputs.end()) {
            for input2 in rt::values(inputs.begin(), inputs.end()) {
                write_unaligned_value(buffer_addr, input1);
                write_unaligned_value(buffer_addr.wrapping_add(size_of::<f64>()), input2);
                check_eq!(4356, m.call_i32(), c"4356 == m.Call()");
                let output = read_unaligned_value::<f64>(buffer_addr);
                write_unaligned_value(buffer_addr, input1);
                write_unaligned_value(buffer_addr.wrapping_add(size_of::<f64>()), input2);
                rt::known(wrapper)(buffer_addr);
                let expected_output = read_unaligned_value::<f64>(buffer_addr);
                if isnan_f64(expected_output) && isnan_f64(output) {
                    continue;
                }
                check_eq!(expected_output, output, c"expected_output == output");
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32TruncTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF32TruncTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF32TruncTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f32_trunc();
        self.test_external_reference_un_op_f32(ref_, Some(f32_trunc_wrapper), ValueHelper::float32_vector());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF32Trunc".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 219), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF32TruncTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF32TruncTest>::new_run_calls_to_external_references_test_run_call_f32_trunc_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF32TruncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_TRUNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32TruncTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32FloorTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF32FloorTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF32FloorTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f32_floor();
        self.test_external_reference_un_op_f32(ref_, Some(f32_floor_wrapper), ValueHelper::float32_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f32_floor_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF32Floor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 225), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF32FloorTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF32FloorTest>::new_run_calls_to_external_references_test_run_call_f32_floor_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF32FloorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_FLOOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32FloorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32CeilTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF32CeilTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF32CeilTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f32_ceil();
        self.test_external_reference_un_op_f32(ref_, Some(f32_ceil_wrapper), ValueHelper::float32_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f32_ceil_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF32Ceil".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 231)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 231), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF32CeilTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF32CeilTest>::new_run_calls_to_external_references_test_run_call_f32_ceil_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF32CeilTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_CEIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32CeilTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f32_nearest_int();
        self.test_external_reference_un_op_f32(ref_, Some(f32_nearest_int_wrapper), ValueHelper::float32_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f32_round_ties_even_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF32RoundTiesEven".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 237), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest>::new_run_calls_to_external_references_test_run_call_f32_round_ties_even_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F32_ROUND_TIES_EVEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF32RoundTiesEvenTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64TruncTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF64TruncTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF64TruncTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f64_trunc();
        self.test_external_reference_un_op_f64(ref_, Some(f64_trunc_wrapper), ValueHelper::float64_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_trunc_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF64Trunc".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 243), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF64TruncTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF64TruncTest>::new_run_calls_to_external_references_test_run_call_f64_trunc_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF64TruncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_TRUNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64TruncTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64FloorTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF64FloorTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF64FloorTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f64_floor();
        self.test_external_reference_un_op_f64(ref_, Some(f64_floor_wrapper), ValueHelper::float64_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_floor_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF64Floor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 249), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF64FloorTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF64FloorTest>::new_run_calls_to_external_references_test_run_call_f64_floor_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF64FloorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_FLOOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64FloorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64CeilTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF64CeilTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF64CeilTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f64_ceil();
        self.test_external_reference_un_op_f64(ref_, Some(f64_ceil_wrapper), ValueHelper::float64_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_ceil_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF64Ceil".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 255)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 255), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 255), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF64CeilTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF64CeilTest>::new_run_calls_to_external_references_test_run_call_f64_ceil_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF64CeilTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_CEIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64CeilTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_f64_nearest_int();
        self.test_external_reference_un_op_f64(ref_, Some(f64_nearest_int_wrapper), ValueHelper::float64_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_f64_round_ties_even_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallF64RoundTiesEven".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 261), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest>::new_run_calls_to_external_references_test_run_call_f64_round_ties_even_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_F64_ROUND_TIES_EVEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallF64RoundTiesEvenTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_int64_to_float32();
        self.test_external_reference_convert_op_f32::<isize>(
            ref_,
            Some(int64_to_float32_wrapper),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_int64_to_float32_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallInt64ToFloat32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 267), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat32Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test>::new_run_calls_to_external_references_test_run_call_int64_to_float32_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallInt64ToFloat32TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_uint64_to_float32();
        self.test_external_reference_convert_op_f32::<usize>(
            ref_,
            Some(uint64_to_float32_wrapper),
            ValueHelper::uint64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_uint64_to_float32_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallUint64ToFloat32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 273)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 273), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat32Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test>::new_run_calls_to_external_references_test_run_call_uint64_to_float32_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallUint64ToFloat32TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_int64_to_float64();
        self.test_external_reference_convert_op::<isize>(
            ref_,
            Some(int64_to_float64_wrapper),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_int64_to_float64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallInt64ToFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 279)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 279), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallInt64ToFloat64Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test>::new_run_calls_to_external_references_test_run_call_int64_to_float64_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallInt64ToFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_INT64_TO_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallInt64ToFloat64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_uint64_to_float64();
        self.test_external_reference_convert_op::<usize>(
            ref_,
            Some(uint64_to_float64_wrapper),
            ValueHelper::uint64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_uint64_to_float64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallUint64ToFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 285)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 285), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 285), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallUint64ToFloat64Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test>::new_run_calls_to_external_references_test_run_call_uint64_to_float64_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallUint64ToFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_UINT64_TO_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallUint64ToFloat64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_float32_to_int64();
        self.test_external_reference_convert_op_with_output_and_return::<f32>(
            ref_,
            Some(float32_to_int64_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float32_to_int64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallFloat32ToInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 291)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 291), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToInt64Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test>::new_run_calls_to_external_references_test_run_call_float32_to_int64_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat32ToInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat32ToInt64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_float32_to_uint64();
        self.test_external_reference_convert_op_with_output_and_return_usize::<f32>(
            ref_,
            Some(float32_to_uint64_wrapper),
            ValueHelper::float32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float32_to_uint64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallFloat32ToUint64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 297)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 297), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallFloat32ToUint64Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test>::new_run_calls_to_external_references_test_run_call_float32_to_uint64_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat32ToUint64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT32_TO_UINT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat32ToUint64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_float64_to_int64();
        self.test_external_reference_convert_op_with_output_and_return::<f64>(
            ref_,
            Some(float64_to_int64_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float64_to_int64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallFloat64ToInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 303), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToInt64Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test>::new_run_calls_to_external_references_test_run_call_float64_to_int64_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat64ToInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat64ToInt64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_float64_to_uint64();
        self.test_external_reference_convert_op_with_output_and_return_usize::<f64>(
            ref_,
            Some(float64_to_uint64_wrapper),
            ValueHelper::float64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float64_to_uint64_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallFloat64ToUint64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 309)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 309), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallFloat64ToUint64Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test>::new_run_calls_to_external_references_test_run_call_float64_to_uint64_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat64ToUint64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_TO_UINT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat64ToUint64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord32CtzTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallWord32CtzTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWord32CtzTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_word32_ctz();
        self.test_external_reference_convert_op_with_return_u32(
            ref_,
            Some(count_trailing_zeros_u32),
            ValueHelper::int32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word32_ctz_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWord32Ctz".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 341)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 341), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 341), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWord32CtzTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWord32CtzTest>::new_run_calls_to_external_references_test_run_call_word32_ctz_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWord32CtzTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_CTZ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord32CtzTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord64CtzTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallWord64CtzTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWord64CtzTest {
    pub unsafe fn test_body(&self) {
        // Word64 operations are not supported on 32 bit.
        if SYSTEM_POINTER_SIZE == 4 {
            return;
        }
        let ref_ = ExternalReference::wasm_word64_ctz();
        self.test_external_reference_convert_op_with_return_usize(
            ref_,
            Some(count_trailing_zeros),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word64_ctz_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWord64Ctz".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 347), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWord64CtzTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWord64CtzTest>::new_run_calls_to_external_references_test_run_call_word64_ctz_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWord64CtzTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_CTZ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord64CtzTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord32PopcntTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallWord32PopcntTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWord32PopcntTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_word32_popcnt();
        self.test_external_reference_convert_op_with_return_u32(
            ref_,
            Some(count_population_u32),
            ValueHelper::int32_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word32_popcnt_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWord32Popcnt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 355), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWord32PopcntTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWord32PopcntTest>::new_run_calls_to_external_references_test_run_call_word32_popcnt_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWord32PopcntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD32_POPCNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord32PopcntTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallWord64PopcntTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallWord64PopcntTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWord64PopcntTest {
    pub unsafe fn test_body(&self) {
        // Word64 operations are not supported on 32 bit.
        if SYSTEM_POINTER_SIZE == 4 {
            return;
        }
        let ref_ = ExternalReference::wasm_word64_popcnt();
        self.test_external_reference_convert_op_with_return_usize(
            ref_,
            Some(count_population_usize),
            ValueHelper::int64_vector(),
        );
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_word64_popcnt_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWord64Popcnt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 361)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 361), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 361), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWord64PopcntTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWord64PopcntTest>::new_run_calls_to_external_references_test_run_call_word64_popcnt_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWord64PopcntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WORD64_POPCNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWord64PopcntTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunCallsToExternalReferencesTestRunCallFloat64PowTest {
    pub base: RunCallsToExternalReferencesTest,
}

rt::derives!(RunCallsToExternalReferencesTestRunCallFloat64PowTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallFloat64PowTest {
    pub unsafe fn test_body(&self) {
        let ref_ = ExternalReference::wasm_float64_pow();
        self.test_external_reference_bin_op(ref_, Some(float64_pow_wrapper), ValueHelper::float64_vector());
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_float64_pow_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallFloat64Pow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 369), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallFloat64PowTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallFloat64PowTest>::new_run_calls_to_external_references_test_run_call_float64_pow_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallFloat64PowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_FLOAT64_POW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallFloat64PowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_10_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type()
            )
        );
        let func_address: usize = rt::fn_address_with(
            func_only_int as unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize,
            rt::Signature::new(10, 0, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_10_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
            ),
        );
        let ret_ = m.call_with_10_args::<isize, isize>(0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_int_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithSignatureOnlyInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 503)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 503), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 503), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest>::new_run_calls_to_external_references_test_run_call_with_signature_only_int_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyIntTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_20_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type()
            )
        );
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
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_20_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(11),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(12),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(13),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(14),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(15),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(16),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(17),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(18),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(19),
                ),
            ),
        );
        let ret_ = m.call_with_20_args::<isize, isize, isize, isize>(
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
        );
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_int20_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithSignatureOnlyInt20".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 570)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 570), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 570), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test>::new_run_calls_to_external_references_test_run_call_with_signature_only_int20_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_INT20_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyInt20TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_3_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type()
            )
        );
        let func_address: usize = rt::fn_address_with(
            test_api_func_simple as unsafe fn(isize, f64, isize) -> isize,
            rt::Signature::new(3, 0b10, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_3_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
            ),
        );
        let ret_ = m.call_isize_isize(0, 1.5, 2);
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_simple_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithMixedSignatureSimple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 598), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_simple_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_SIMPLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureSimpleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_11_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type()
            )
        );
        let func_address: usize = rt::fn_address_with(
            test_api_func as unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize,
            rt::Signature::new(11, 0b1010101010, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_11_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
            ),
        );
        let ret_ = m.call_isize_f64(0, 1.5, 2, 3.5, 4, 5.5, 6, 7.5, 8, 9.5, 10);
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithMixedSignature".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 630)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 630), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 630), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_20_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type()
            )
        );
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
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_20_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(11),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(12),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(13),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(14),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(15),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(16),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(17),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(18),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(19),
                ),
            ),
        );
        let ret_ = m.call_with_20_args::<f64, f64, isize, isize>(
            0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
        );
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithMixedSignatureDoubleInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 674)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 674), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 674), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_20_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type()
            )
        );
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
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_20_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(11),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(12),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(13),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(14),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(15),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(16),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(17),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(18),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(19),
                ),
            ),
        );
        let ret_ = m.call_with_20_args::<f64, isize, f64, isize>(
            0.5, 1, 2.5, 3, 4.5, 5, 6.5, 7, 8.5, 9, 10.5, 11, 12.5, 13, 14.5, 15, 16.5, 17, 18.5, 19,
        );
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_alt_test_test_info()
{
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithMixedSignatureDoubleIntAlt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 718)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 718), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 718), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_double_int_alt_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_DOUBLE_INT_ALT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureDoubleIntAltTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_20_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64()
            )
        );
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
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_20_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(11),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(12),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(13),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(14),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(15),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(16),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(17),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(18),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(19),
                ),
            ),
        );
        let ret_ = m.call_with_20_args::<isize, isize, f64, f64>(
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10.5, 11.5, 12.5, 13.5, 14.5, 15.5, 16.5, 17.5, 18.5, 19.5,
        );
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithMixedSignatureIntDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 761)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 761), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 761), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_20_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type(),
                machine_type_for_c_type_f64()
            )
        );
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
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_20_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(11),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(12),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(13),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(14),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(15),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(16),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(17),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(18),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(19),
                ),
            ),
        );
        let ret_ = m.call_with_20_args::<isize, f64, isize, f64>(
            0, 1.5, 2, 3.5, 4, 5.5, 6, 7.5, 8, 9.5, 10, 11.5, 12, 13.5, 14, 15.5, 16, 17.5, 18, 19.5,
        );
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_alt_test_test_info()
{
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithMixedSignatureIntDoubleAlt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 805)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 805), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 805), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest>::new_run_calls_to_external_references_test_run_call_with_mixed_signature_int_double_alt_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_MIXED_SIGNATURE_INT_DOUBLE_ALT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithMixedSignatureIntDoubleAltTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_10_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64()
            )
        );
        let func_address: usize = rt::fn_address_with(
            func_only_double as unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64) -> isize,
            rt::Signature::new(10, 0b1111111111, false),
        );
        let func_type = ExternalReferenceType::FAST_C_CALL;
        let mut func = ApiFunction::new(func_address);
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_10_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
            ),
        );
        let ret_ = m.call_with_10_args::<f64, f64>(0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5);
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_double_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithSignatureOnlyDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 837)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 837), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 837), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest>::new_run_calls_to_external_references_test_run_call_with_signature_only_double_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test, base: RunCallsToExternalReferencesTest);

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<isize>::construct_with_20_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64(),
                machine_type_for_c_type_f64()
            )
        );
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
        let ref_ = ExternalReference::create_api_function(func.p(), func_type);
        let function = rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).external_constant(ref_);
        rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).return_(
            rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).call_c_function_with_20_cargs(
                function,
                optional_3::from_value_2(*MACHINE_TYPE.p()),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(0),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(1),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(2),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(3),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(4),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(5),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(6),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(7),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(8),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(9),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(10),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(11),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(12),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(13),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(14),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(15),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(16),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(17),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(18),
                ),
                make_pair::<MachineType, Ptr<Node>, _, _, _, _>(
                    machine_type_for_c_type_f64(),
                    rt::base_after!(m, CallHelper<isize>, RawMachineAssembler).parameter(19),
                ),
            ),
        );
        let ret_ = m.call_with_20_args::<f64, f64, f64, f64>(
            0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5, 10.5, 11.5, 12.5, 13.5, 14.5, 15.5, 16.5, 17.5, 18.5,
            19.5,
        );
        let _cmp = ret_ == 42;
        rt::check!(_cmp, v8_fatal, c"ret == 42");
    }
}

pub static RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_calls_to_external_references_test_run_call_with_signature_only_double20_test_test_info() {
    *RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunCallsToExternalReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunCallWithSignatureOnlyDouble20".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 881)).0), get_type_id_run_calls_to_external_references_test(), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 881), SuiteApiResolver::<RunCallsToExternalReferencesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-calls-to-external-references-unittest.cc".p(), 881), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test>(TestFactoryImpl::<RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test>::new_run_calls_to_external_references_test_run_call_with_signature_only_double20_test())).0).release().cast())
    };
}

impl RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RunCallsToExternalReferencesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_CALLS_TO_EXTERNAL_REFERENCES_TEST_RUN_CALL_WITH_SIGNATURE_ONLY_DOUBLE20_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunCallsToExternalReferencesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunCallsToExternalReferencesTestRunCallWithSignatureOnlyDouble20TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
