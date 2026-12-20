// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-compiler-unittest.cc

use crate::lib::memory::{
    UniquePtrWasmCallDescriptorTestRegress1174500Test, UniquePtrWasmCallDescriptorTestTestExternRefIsGroupedTest,
    UniquePtrWasmTypeCheckConfigTestEqualityAndHashTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::wasm_compiler_definitions::{
    SubtypeCheckExactness, WasmCallKind, WasmTypeCheckConfig, get_wasm_call_descriptor, hash_value,
};
use crate::src::wasm::value_type::{
    ValueType, WASM_ANY_REF, WASM_EQ_REF, WASM_EXTERN_REF, WASM_F32, WASM_FUNC_REF, WASM_I32, WASM_S128,
};
use crate::src::wasm::wasm_linkage::{FP_PARAM_REGISTERS, FP_RETURN_REGISTERS};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_usize, cmp_helper_ne_wasm_type_check_config,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_call_descriptor_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl WasmCallDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const WASM_CALL_DESCRIPTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
        type_info: std::ptr::null(),
        slots: WasmCallDescriptorTestVtable {
            destroy: WasmCallDescriptorTest::destroy,
            delete: |p0| unsafe {
                WasmCallDescriptorTest::destroy(p0);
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
pub struct WasmCallDescriptorTestTestExternRefIsGroupedTest {
    pub base: WasmCallDescriptorTest,
}

impl WasmCallDescriptorTestTestExternRefIsGroupedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max_count: usize = 30;
        rt::local!(params, [ValueType; 30]);
        rt::construct_array(params as *mut ValueType, rt::len(params), |e_1| *e_1 = ValueType::new());
        let mut i: usize = 0;
        while i < max_count {
            *(params as *mut ValueType).add(i) = WASM_EXTERN_REF.base.to_value_type();
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(i + 1 < max_count),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            27,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i + 1 < kMaxCount".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            *(params as *mut ValueType).add(i + 1) = WASM_I32.to_value_type();
            i += 2;
        }
        let mut count: usize = 1;
        while count <= max_count {
            let sig = Signature::<ValueType>::new(/* return_count= */ 0, count, params as *const ValueType);
            let desc = get_wasm_call_descriptor::<ValueType>(
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                &raw const sig,
                WasmCallKind::WasmFunction,
                false,
            );
            // The WasmInstance is the implicit first parameter.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"count + 1".as_ptr(),
                    c"desc->ParameterCount()".as_ptr(),
                    &(count + 1),
                    &CallDescriptor::parameter_count(desc),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            37,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut has_untagged_stack_param = false;
            let mut has_tagged_register_param = false;
            let mut max_tagged_stack_location: i32 = i32::MIN;
            let mut min_untagged_stack_location: i32 = i32::MAX;
            let mut i: usize = 1;
            while i < CallDescriptor::parameter_count(desc) {
                // InputLocation i + 1, because target is the first input.
                let location = CallDescriptor::get_input_location(desc, i + 1);
                if CallDescriptor::get_parameter_type(desc, i).IsTagged() {
                    if location.is_register() {
                        has_tagged_register_param = true;
                    } else {
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(location.is_caller_frame_slot()),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::NonFatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                            __size: 51,
                                            _of: std::marker::PhantomData,
                                        },
                                        50,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"location.IsCallerFrameSlot()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                            }
                        }
                        max_tagged_stack_location = max_tagged_stack_location.max(location.as_caller_frame_slot());
                    }
                } else {
                    // !isTagged()
                    if location.is_caller_frame_slot() {
                        has_untagged_stack_param = true;
                        min_untagged_stack_location = min_untagged_stack_location.min(location.as_caller_frame_slot());
                    } else {
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(location.is_register()),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::NonFatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                            __size: 51,
                                            _of: std::marker::PhantomData,
                                        },
                                        60,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"location.IsRegister()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
            // There should never be a tagged parameter in a register and an untagged
            // parameter on the stack at the same time.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"false".as_ptr(),
                    c"has_tagged_register_param && has_untagged_stack_param".as_ptr(),
                    &false,
                    &(has_tagged_register_param && has_untagged_stack_param),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            66,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            max_tagged_stack_location < min_untagged_stack_location
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            67,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"max_tagged_stack_location < min_untagged_stack_location".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            count += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCallDescriptorTestTestExternRefIsGroupedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCallDescriptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestExternRefIsGrouped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_type_id_wasm_call_descriptor_test(),
            SuiteApiResolver::<WasmCallDescriptorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<WasmCallDescriptorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrWasmCallDescriptorTestTestExternRefIsGroupedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCallDescriptorTestTestExternRefIsGroupedTest>>(TestFactoryImplVtable::<WasmCallDescriptorTestTestExternRefIsGroupedTest>::new_wasm_call_descriptor_test_test_extern_ref_is_grouped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCallDescriptorTestTestExternRefIsGroupedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCallDescriptorTest::construct(this as *mut WasmCallDescriptorTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CALL_DESCRIPTOR_TEST_TEST_EXTERN_REF_IS_GROUPED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCallDescriptorTest::destroy(this as *mut WasmCallDescriptorTest); }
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
    type_info: std::ptr::null(),
    slots: WasmCallDescriptorTestTestExternRefIsGroupedTestVtable {
        destroy: WasmCallDescriptorTestTestExternRefIsGroupedTest::destroy,
        delete: |p0| unsafe {
            WasmCallDescriptorTestTestExternRefIsGroupedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCallDescriptorTestTestExternRefIsGroupedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTestRegress1174500Test {
    pub base: WasmCallDescriptorTest,
}

impl WasmCallDescriptorTestRegress1174500Test {
    pub unsafe fn test_body(this: *mut Self) {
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
        rt::construct_array(types as *mut ValueType, rt::len(types), |e_1| *e_1 = ValueType::new());
        // One S128 return slot which shouldn't be padded unless the arguments area
        // of the frame requires it.
        for i in 0..return_registers {
            *(types as *mut ValueType).offset(i as isize) = WASM_F32.to_value_type();
        }
        (*types)[2] = WASM_S128.to_value_type();
        // One F32 parameter slot to misalign the parameter area.
        for i in 0..param_registers {
            *(types as *mut ValueType).offset((returns + i) as isize) = WASM_F32.to_value_type();
        }
        (*types)[9] = WASM_F32.to_value_type();
        let sig = Signature::<ValueType>::new(returns as usize, params as usize, types as *const ValueType);
        let desc = get_wasm_call_descriptor::<ValueType>(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            &raw const sig,
            WasmCallKind::WasmFunction,
            false,
        );
        // Get the location of our stack parameter slot. Skip the implicit Wasm
        // instance parameter.
        let last_param =
            CallDescriptor::get_input_location(desc, (rt::len(FP_PARAM_REGISTERS.p()) as i32 + 1 + 1) as usize);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(last_param.is_caller_frame_slot()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"last_param.IsCallerFrameSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"MachineType::Float32()".as_ptr(),
                c"last_param.GetType()".as_ptr(),
                &MachineType::Float32(),
                &last_param.get_type(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"last_param.GetLocation()".as_ptr(),
                &-1,
                &last_param.get_location(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let return_location =
            CallDescriptor::get_return_location(desc, (rt::len(FP_RETURN_REGISTERS.p()) as i32 + 1 - 1) as usize);
        // The stack return slot should be right above our last parameter, and any
        // argument padding slots. The return slot itself should not be padded.
        let padding: i32 = 0;
        let first_return_slot: i32 = -1 - (padding + 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(return_location.is_caller_frame_slot()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"return_location.IsCallerFrameSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MachineType, MachineType>(
                &raw mut gtest_ar,
                c"MachineType::Simd128()".as_ptr(),
                c"return_location.GetType()".as_ptr(),
                &MachineType::Simd128(),
                &return_location.get_type(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"first_return_slot".as_ptr(),
                c"return_location.GetLocation()".as_ptr(),
                &raw const first_return_slot,
                &return_location.get_location(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_CALL_DESCRIPTOR_TEST_REGRESS_1174500_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_call_descriptor_test_regress_1174500_test_test_info() {
    *WASM_CALL_DESCRIPTOR_TEST_REGRESS_1174500_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCallDescriptorTestRegress1174500Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCallDescriptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress_1174500".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_wasm_call_descriptor_test(),
            SuiteApiResolver::<WasmCallDescriptorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<WasmCallDescriptorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrWasmCallDescriptorTestRegress1174500Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCallDescriptorTestRegress1174500Test>>(TestFactoryImplVtable::<WasmCallDescriptorTestRegress1174500Test>::new_wasm_call_descriptor_test_regress_1174500_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCallDescriptorTestRegress1174500Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCallDescriptorTest::construct(this as *mut WasmCallDescriptorTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CALL_DESCRIPTOR_TEST_REGRESS1174500_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCallDescriptorTest::destroy(this as *mut WasmCallDescriptorTest); }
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
    type_info: std::ptr::null(),
    slots: WasmCallDescriptorTestRegress1174500TestVtable {
        destroy: WasmCallDescriptorTestRegress1174500Test::destroy,
        delete: |p0| unsafe {
            WasmCallDescriptorTestRegress1174500Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCallDescriptorTestRegress1174500Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeCheckConfigTestEqualityAndHashTest {
    pub base: Test,
}

impl WasmTypeCheckConfigTestEqualityAndHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        let c1 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.base.to_value_type(),
            to: WASM_FUNC_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c2 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.base.to_value_type(),
            to: WASM_FUNC_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_from = WasmTypeCheckConfig {
            from: WASM_EXTERN_REF.base.to_value_type(),
            to: WASM_FUNC_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_from_no_i31 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.as_non_i31().base.to_value_type(),
            to: WASM_FUNC_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_to = WasmTypeCheckConfig {
            from: WASM_ANY_REF.base.to_value_type(),
            to: WASM_EQ_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::MayBeSubtype,
        };
        let c_diff_exact1 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.base.to_value_type(),
            to: WASM_FUNC_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::ExactMatchOnly,
        };
        let c_diff_exact2 = WasmTypeCheckConfig {
            from: WASM_ANY_REF.base.to_value_type(),
            to: WASM_FUNC_REF.base.to_value_type(),
            exactness: SubtypeCheckExactness::ExactMatchLastSupertype,
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5::<WasmTypeCheckConfig>(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c2".as_ptr(),
                &raw const c1,
                &raw const c2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c2)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_type_check_config(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_from".as_ptr(),
                &raw const c1,
                &raw const c_diff_from,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_from)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_from),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_type_check_config(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_from_no_i31".as_ptr(),
                &raw const c1,
                &raw const c_diff_from_no_i31,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_from_no_i31)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_from_no_i31),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_type_check_config(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_to".as_ptr(),
                &raw const c1,
                &raw const c_diff_to,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_to)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_to),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_type_check_config(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_exact1".as_ptr(),
                &raw const c1,
                &raw const c_diff_exact1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_exact1)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_exact1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_type_check_config(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_exact2".as_ptr(),
                &raw const c1,
                &raw const c_diff_exact2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_exact2)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_exact2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_type_check_config(
                &raw mut gtest_ar,
                c"c_diff_exact1".as_ptr(),
                c"c_diff_exact2".as_ptr(),
                &raw const c_diff_exact1,
                &raw const c_diff_exact2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"hash_value(c_diff_exact1)".as_ptr(),
                c"hash_value(c_diff_exact2)".as_ptr(),
                &hash_value(&raw const c_diff_exact1),
                &hash_value(&raw const c_diff_exact2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_type_check_config_test_equality_and_hash_test_test_info() {
    *WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTypeCheckConfigTestEqualityAndHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTypeCheckConfigTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EqualityAndHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrWasmTypeCheckConfigTestEqualityAndHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTypeCheckConfigTestEqualityAndHashTest>>(TestFactoryImplVtable::<WasmTypeCheckConfigTestEqualityAndHashTest>::new_wasm_type_check_config_test_equality_and_hash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTypeCheckConfigTestEqualityAndHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const WASM_TYPE_CHECK_CONFIG_TEST_EQUALITY_AND_HASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: WasmTypeCheckConfigTestEqualityAndHashTestVtable {
        destroy: WasmTypeCheckConfigTestEqualityAndHashTest::destroy,
        delete: |p0| unsafe {
            WasmTypeCheckConfigTestEqualityAndHashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTypeCheckConfigTestEqualityAndHashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
