// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-compiler-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWasmCallDescriptorTestRegress1174500Test, UniquePtrWasmCallDescriptorTestTestExternRefIsGroupedTest,
    UniquePtrWasmTypeCheckConfigTestEqualityAndHashTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::wasm_compiler_definitions::{
    SubtypeCheckExactness, WasmCallKind, WasmTypeCheckConfig, get_wasm_call_descriptor, hash_value,
};
use crate::src::wasm::value_type::{
    ValueType, WASM_ANY_REF, WASM_EQ_REF, WASM_EXTERN_REF, WASM_F32, WASM_FUNC_REF, WASM_I32, WASM_S128,
};
use crate::src::wasm::wasm_linkage::{FP_PARAM_REGISTERS, FP_RETURN_REGISTERS};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_wasm_type_check_config;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_call_descriptor_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_ne_3,
    expect_ne_5, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest {
    pub base: TestWithZone,
}

rt::derives!(WasmCallDescriptorTest, base: TestWithZone);

impl WasmCallDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_CALL_DESCRIPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTestVtable {
    pub destroy: unsafe fn(*mut WasmCallDescriptorTest),
    pub delete: unsafe fn(*mut WasmCallDescriptorTest),
    pub set_up: unsafe fn(*mut WasmCallDescriptorTest),
    pub tear_down: unsafe fn(*mut WasmCallDescriptorTest),
    pub test_body: unsafe fn(*mut WasmCallDescriptorTest),
    pub setup: unsafe fn(*mut WasmCallDescriptorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CALL_DESCRIPTOR_TEST_VTABLE: rt::Const<(rt::VTable<WasmCallDescriptorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCallDescriptorTestVtable {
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
pub struct WasmCallDescriptorTestTestExternRefIsGroupedTest {
    pub base: WasmCallDescriptorTest,
}

rt::derives!(WasmCallDescriptorTestTestExternRefIsGroupedTest, base: WasmCallDescriptorTest);

impl WasmCallDescriptorTestTestExternRefIsGroupedTest {
    pub unsafe fn test_body(&self) {
        let max_count: usize = 30;
        rt::local!(params, [ValueType; 30]);
        rt::construct_array(params.cast::<ValueType>(), rt::len(params), |e_1| *e_1.m() = ValueType::new());
        let mut i: usize = 0;
        while i < max_count {
            *params.cast::<ValueType>().add(i).m() = WASM_EXTERN_REF.to_value_type();
            expect_true!(
                i + 1 < max_count,
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
                c"i + 1 < kMaxCount",
                27
            );
            *params.cast::<ValueType>().add(i + 1).m() = WASM_I32.to_value_type();
            i += 2;
        }
        let mut count: usize = 1;
        while count <= max_count {
            {
                let mut sig = FunctionSig::new(/* return_count= */ 0, count, params.cast());
                let desc = get_wasm_call_descriptor(self.zone(), sig.p(), WasmCallKind::WasmFunction, false);
                // The WasmInstance is the implicit first parameter.
                expect_eq!(
                    Ptr::to(&mut (count + 1)),
                    Ptr::to(&mut desc.parameter_count()),
                    usize,
                    usize,
                    c"count + 1",
                    c"desc->ParameterCount()",
                    c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
                    37
                );
                let mut has_untagged_stack_param = false;
                let mut has_tagged_register_param = false;
                let mut max_tagged_stack_location: i32 = i32::MIN;
                let mut min_untagged_stack_location: i32 = i32::MAX;
                let mut i: usize = 1;
                while i < desc.parameter_count() {
                    // InputLocation i + 1, because target is the first input.
                    let location = desc.get_input_location(i + 1);
                    if desc.get_parameter_type(i).IsTagged() {
                        if location.is_register() {
                            has_tagged_register_param = true;
                        } else {
                            expect_true!(
                                location.is_caller_frame_slot(),
                                c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
                                c"location.IsCallerFrameSlot()",
                                50
                            );
                            max_tagged_stack_location = max_tagged_stack_location.max(location.as_caller_frame_slot());
                        }
                    } else {
                        // !isTagged()
                        if location.is_caller_frame_slot() {
                            has_untagged_stack_param = true;
                            min_untagged_stack_location =
                                min_untagged_stack_location.min(location.as_caller_frame_slot());
                        } else {
                            expect_true_2!(
                                location.is_register(),
                                c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
                                c"location.IsRegister()",
                                60
                            );
                        }
                    }
                    i += 1;
                }
                // There should never be a tagged parameter in a register and an untagged
                // parameter on the stack at the same time.
                expect_eq!(
                    Ptr::to(&mut false),
                    Ptr::to(&mut (has_tagged_register_param && has_untagged_stack_param)),
                    bool,
                    bool,
                    c"false",
                    c"has_tagged_register_param && has_untagged_stack_param",
                    c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
                    66
                );
                expect_true_2!(
                    max_tagged_stack_location < min_untagged_stack_location,
                    c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
                    c"max_tagged_stack_location < min_untagged_stack_location",
                    67
                );
            }
            count += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCallDescriptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestExternRefIsGrouped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 21)).0), get_type_id_wasm_call_descriptor_test(), SuiteApiResolver::<WasmCallDescriptorTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), 21), SuiteApiResolver::<WasmCallDescriptorTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), 21), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCallDescriptorTestTestExternRefIsGroupedTest>(TestFactoryImpl::<WasmCallDescriptorTestTestExternRefIsGroupedTest>::new_wasm_call_descriptor_test_test_extern_ref_is_grouped_test())).0).release().cast())
    };
}

impl WasmCallDescriptorTestTestExternRefIsGroupedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCallDescriptorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_CALL_DESCRIPTOR_TEST_TEST_EXTERN_REF_IS_GROUPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCallDescriptorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTestTestExternRefIsGroupedTestVtable {
    pub destroy: unsafe fn(*mut WasmCallDescriptorTestTestExternRefIsGroupedTest),
    pub delete: unsafe fn(*mut WasmCallDescriptorTestTestExternRefIsGroupedTest),
    pub set_up: unsafe fn(*mut WasmCallDescriptorTestTestExternRefIsGroupedTest),
    pub tear_down: unsafe fn(*mut WasmCallDescriptorTestTestExternRefIsGroupedTest),
    pub test_body: unsafe fn(*mut WasmCallDescriptorTestTestExternRefIsGroupedTest),
    pub setup: unsafe fn(*mut WasmCallDescriptorTestTestExternRefIsGroupedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CALL_DESCRIPTOR_TEST_TEST_EXTERN_REF_IS_GROUPED_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCallDescriptorTestTestExternRefIsGroupedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCallDescriptorTestTestExternRefIsGroupedTestVtable {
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
pub struct WasmCallDescriptorTestRegress1174500Test {
    pub base: WasmCallDescriptorTest,
}

rt::derives!(WasmCallDescriptorTestRegress1174500Test, base: WasmCallDescriptorTest);

impl WasmCallDescriptorTestRegress1174500Test {
    pub unsafe fn test_body(&self) {
        // Our test signature should have just enough params and returns to force
        // 1 param and 1 return to be allocated as stack slots. Use FP registers to
        // avoid interference with implicit parameters, like the Wasm Instance.
        let param_registers = rt::len(FP_PARAM_REGISTERS.p()) as i32;
        let params = rt::len(FP_PARAM_REGISTERS.p()) as i32 + 1;
        let return_registers = rt::len(FP_RETURN_REGISTERS.p()) as i32;
        let returns = rt::len(FP_RETURN_REGISTERS.p()) as i32 + 1;
        rt::local!(
            types,
            [ValueType;
                (rt::len(FP_RETURN_REGISTERS.p()) as i32 + 1 + (rt::len(FP_PARAM_REGISTERS.p()) as i32 + 1)) as usize]
        );
        rt::construct_array(types.cast::<ValueType>(), rt::len(types), |e_1| *e_1.m() = ValueType::new());
        // One S128 return slot which shouldn't be padded unless the arguments area
        // of the frame requires it.
        for i in 0..return_registers {
            *types.cast::<ValueType>().offset(i as isize).m() = WASM_F32.to_value_type();
        }
        types.m()[rt::len(FP_RETURN_REGISTERS.p()) as i32 as usize] = WASM_S128.to_value_type();
        // One F32 parameter slot to misalign the parameter area.
        for i in 0..param_registers {
            *types.cast::<ValueType>().offset((returns + i) as isize).m() = WASM_F32.to_value_type();
        }
        types.m()[(rt::len(FP_RETURN_REGISTERS.p()) as i32 + 1 + rt::len(FP_PARAM_REGISTERS.p()) as i32) as usize] =
            WASM_F32.to_value_type();
        let mut sig = FunctionSig::new(returns as usize, params as usize, types.cast());
        let desc = get_wasm_call_descriptor(self.zone(), sig.p(), WasmCallKind::WasmFunction, false);
        // Get the location of our stack parameter slot. Skip the implicit Wasm
        // instance parameter.
        let last_param = desc.get_input_location((rt::len(FP_PARAM_REGISTERS.p()) as i32 + 1 + 1) as usize);
        expect_true!(
            last_param.is_caller_frame_slot(),
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            c"last_param.IsCallerFrameSlot()",
            95
        );
        expect_eq!(
            Ptr::to(&mut MachineType::Float32()),
            Ptr::to(&mut last_param.get_type()),
            MachineType,
            MachineType,
            c"MachineType::Float32()",
            c"last_param.GetType()",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            96
        );
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut last_param.get_location()),
            i32,
            i32,
            c"-1",
            c"last_param.GetLocation()",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            97
        );
        let return_location = desc.get_return_location((rt::len(FP_RETURN_REGISTERS.p()) as i32 + 1 - 1) as usize);
        // The stack return slot should be right above our last parameter, and any
        // argument padding slots. The return slot itself should not be padded.
        let padding: i32 = 0;
        let first_return_slot: i32 = -1 - (padding + 1);
        expect_true!(
            return_location.is_caller_frame_slot(),
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            c"return_location.IsCallerFrameSlot()",
            109
        );
        expect_eq!(
            Ptr::to(&mut MachineType::Simd128()),
            Ptr::to(&mut return_location.get_type()),
            MachineType,
            MachineType,
            c"MachineType::Simd128()",
            c"return_location.GetType()",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            110
        );
        expect_eq_2!(
            first_return_slot.p(),
            Ptr::to(&mut return_location.get_location()),
            i32,
            i32,
            c"first_return_slot",
            c"return_location.GetLocation()",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            111
        );
    }
}

pub static WASM_CALL_DESCRIPTOR_TEST_REGRESS_1174500_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_call_descriptor_test_regress_1174500_test_test_info() {
    *WASM_CALL_DESCRIPTOR_TEST_REGRESS_1174500_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCallDescriptorTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress_1174500".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_type_id_wasm_call_descriptor_test(), SuiteApiResolver::<WasmCallDescriptorTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), 71), SuiteApiResolver::<WasmCallDescriptorTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCallDescriptorTestRegress1174500Test>(TestFactoryImpl::<WasmCallDescriptorTestRegress1174500Test>::new_wasm_call_descriptor_test_regress_1174500_test())).0).release().cast())
    };
}

impl WasmCallDescriptorTestRegress1174500Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCallDescriptorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_CALL_DESCRIPTOR_TEST_REGRESS1174500_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCallDescriptorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTestRegress1174500TestVtable {
    pub destroy: unsafe fn(*mut WasmCallDescriptorTestRegress1174500Test),
    pub delete: unsafe fn(*mut WasmCallDescriptorTestRegress1174500Test),
    pub set_up: unsafe fn(*mut WasmCallDescriptorTestRegress1174500Test),
    pub tear_down: unsafe fn(*mut WasmCallDescriptorTestRegress1174500Test),
    pub test_body: unsafe fn(*mut WasmCallDescriptorTestRegress1174500Test),
    pub setup: unsafe fn(*mut WasmCallDescriptorTestRegress1174500Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CALL_DESCRIPTOR_TEST_REGRESS1174500_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCallDescriptorTestRegress1174500TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCallDescriptorTestRegress1174500TestVtable {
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
pub struct WasmTypeCheckConfigTestEqualityAndHashTest {
    pub base: Test,
}

rt::derives!(WasmTypeCheckConfigTestEqualityAndHashTest, base: Test);

impl WasmTypeCheckConfigTestEqualityAndHashTest {
    pub unsafe fn test_body(&self) {
        let c1 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.to_value_type(),
            to: WASM_FUNC_REF.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c2 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.to_value_type(),
            to: WASM_FUNC_REF.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_from = WasmTypeCheckConfig {
            from: WASM_EXTERN_REF.to_value_type(),
            to: WASM_FUNC_REF.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_from_no_i31 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.as_non_i31().to_value_type(),
            to: WASM_FUNC_REF.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_to = WasmTypeCheckConfig {
            from: WASM_ANY_REF.to_value_type(),
            to: WASM_EQ_REF.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_exact1 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.to_value_type(),
            to: WASM_FUNC_REF.to_value_type(),
            exactness: SubtypeCheckExactness::ExactMatchOnly,
        };
        let c_diff_exact2 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.to_value_type(),
            to: WASM_FUNC_REF.to_value_type(),
            exactness: SubtypeCheckExactness::ExactMatchLastSupertype,
        };
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_7::<WasmTypeCheckConfig>(c"c1".p(), c"c2".p(), c1.p(), c2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        131,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut hash_value(c1.p())),
            Ptr::to(&mut hash_value(c2.p())),
            usize,
            usize,
            c"hash_value(c1)",
            c"hash_value(c2)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            132
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wasm_type_check_config(c"c1".p(), c"c_diff_from".p(), c1.p(), c_diff_from.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        134,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_3!(
            Ptr::to(&mut hash_value(c1.p())),
            Ptr::to(&mut hash_value(c_diff_from.p())),
            c"hash_value(c1)",
            c"hash_value(c_diff_from)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            135
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wasm_type_check_config(c"c1".p(), c"c_diff_from_no_i31".p(), c1.p(), c_diff_from_no_i31.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        137,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_3!(
            Ptr::to(&mut hash_value(c1.p())),
            Ptr::to(&mut hash_value(c_diff_from_no_i31.p())),
            c"hash_value(c1)",
            c"hash_value(c_diff_from_no_i31)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            138
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wasm_type_check_config(c"c1".p(), c"c_diff_to".p(), c1.p(), c_diff_to.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        140,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_3!(
            Ptr::to(&mut hash_value(c1.p())),
            Ptr::to(&mut hash_value(c_diff_to.p())),
            c"hash_value(c1)",
            c"hash_value(c_diff_to)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            141
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wasm_type_check_config(c"c1".p(), c"c_diff_exact1".p(), c1.p(), c_diff_exact1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        143,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_3!(
            Ptr::to(&mut hash_value(c1.p())),
            Ptr::to(&mut hash_value(c_diff_exact1.p())),
            c"hash_value(c1)",
            c"hash_value(c_diff_exact1)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            144
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wasm_type_check_config(c"c1".p(), c"c_diff_exact2".p(), c1.p(), c_diff_exact2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        146,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_3!(
            Ptr::to(&mut hash_value(c1.p())),
            Ptr::to(&mut hash_value(c_diff_exact2.p())),
            c"hash_value(c1)",
            c"hash_value(c_diff_exact2)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            147
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wasm_type_check_config(c"c_diff_exact1".p(), c"c_diff_exact2".p(), c_diff_exact1.p(), c_diff_exact2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(),
                        149,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_5!(
            Ptr::to(&mut hash_value(c_diff_exact1.p())),
            Ptr::to(&mut hash_value(c_diff_exact2.p())),
            c"hash_value(c_diff_exact1)",
            c"hash_value(c_diff_exact2)",
            c"../../test/unittests/wasm/wasm-compiler-unittest.cc",
            150
        );
    }
}

pub static WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_type_check_config_test_equality_and_hash_test_test_info() {
    *WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTypeCheckConfigTest".p(), rt::zeroed!(allocator<i8>))).0), c"EqualityAndHash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), 115), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-compiler-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTypeCheckConfigTestEqualityAndHashTest>(TestFactoryImpl::<WasmTypeCheckConfigTestEqualityAndHashTest>::new_wasm_type_check_config_test_equality_and_hash_test())).0).release().cast())
    };
}

impl WasmTypeCheckConfigTestEqualityAndHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeCheckConfigTestEqualityAndHashTestVtable {
    pub destroy: unsafe fn(*mut WasmTypeCheckConfigTestEqualityAndHashTest),
    pub delete: unsafe fn(*mut WasmTypeCheckConfigTestEqualityAndHashTest),
    pub set_up: unsafe fn(*mut WasmTypeCheckConfigTestEqualityAndHashTest),
    pub tear_down: unsafe fn(*mut WasmTypeCheckConfigTestEqualityAndHashTest),
    pub test_body: unsafe fn(*mut WasmTypeCheckConfigTestEqualityAndHashTest),
    pub setup: unsafe fn(*mut WasmTypeCheckConfigTestEqualityAndHashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTypeCheckConfigTestEqualityAndHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmTypeCheckConfigTestEqualityAndHashTestVtable {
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
