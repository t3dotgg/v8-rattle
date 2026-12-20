// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-compiler-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_e1e1, unique_ptr_f347, unique_ptr_f5ac};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::wasm_compiler_definitions::{
    GetWasmCallDescriptor_ValueType, WasmTypeCheckConfig, hash_value, kExactMatchLastSupertype, kExactMatchOnly,
    kMayBeSubtype, kWasmFunction,
};
use crate::src::wasm::value_type::{
    ValueType, kWasmAnyRef, kWasmEqRef, kWasmExternRef, kWasmF32, kWasmFuncRef, kWasmI32, kWasmS128,
};
use crate::src::wasm::wasm_linkage::{kFpParamRegisters, kFpReturnRegisters};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_fcc2, internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCallDescriptorTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest_vtable {
    pub destroy: unsafe fn(*mut WasmCallDescriptorTest),
    pub delete: unsafe fn(*mut WasmCallDescriptorTest),
    pub SetUp: unsafe fn(*mut WasmCallDescriptorTest),
    pub TearDown: unsafe fn(*mut WasmCallDescriptorTest),
    pub TestBody: unsafe fn(*mut WasmCallDescriptorTest),
    pub Setup: unsafe fn(*mut WasmCallDescriptorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCallDescriptorTest_VTABLE: rt::Const<(rt::VTable<WasmCallDescriptorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCallDescriptorTest_vtable {
            destroy: WasmCallDescriptorTest::dtor,
            delete: |p0| unsafe {
                WasmCallDescriptorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCallDescriptorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmCallDescriptorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest_TestExternRefIsGrouped_Test {
    pub base: WasmCallDescriptorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest_TestExternRefIsGrouped_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCallDescriptorTest_TestExternRefIsGrouped_Test),
    pub delete: unsafe fn(*mut WasmCallDescriptorTest_TestExternRefIsGrouped_Test),
    pub SetUp: unsafe fn(*mut WasmCallDescriptorTest_TestExternRefIsGrouped_Test),
    pub TearDown: unsafe fn(*mut WasmCallDescriptorTest_TestExternRefIsGrouped_Test),
    pub TestBody: unsafe fn(*mut WasmCallDescriptorTest_TestExternRefIsGrouped_Test),
    pub Setup:
        unsafe fn(*mut WasmCallDescriptorTest_TestExternRefIsGrouped_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCallDescriptorTest_TestExternRefIsGrouped_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCallDescriptorTest_TestExternRefIsGrouped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCallDescriptorTest_TestExternRefIsGrouped_Test_vtable {
        destroy: WasmCallDescriptorTest_TestExternRefIsGrouped_Test::dtor,
        delete: |p0| unsafe {
            WasmCallDescriptorTest_TestExternRefIsGrouped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCallDescriptorTest_TestExternRefIsGrouped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCallDescriptorTest_TestExternRefIsGrouped_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kMaxCount: usize = 30;
        rt::local!(params, [ValueType; 30]);
        rt::construct_array(params as *mut ValueType, rt::len(params), |e_1| *e_1 = ValueType::new());
        let mut i: usize = 0;
        while i < kMaxCount {
            *(params as *mut ValueType).add(i) = kWasmExternRef.base.to_ValueType();
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(i.wrapping_add(1) < kMaxCount),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            27,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_5.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i + 1 < kMaxCount".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_5.live()
                            }),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            *(params as *mut ValueType).add(i.wrapping_add(1)) = kWasmI32.to_ValueType();
            i = i.wrapping_add(2);
        }
        let mut count: usize = 1;
        while count <= kMaxCount {
            let sig = Signature::<ValueType>::new(/* return_count= */ 0, count, params as *const ValueType);
            let desc = GetWasmCallDescriptor_ValueType(
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                &raw const sig,
                kWasmFunction,
                false,
            );
            // The WasmInstance is the implicit first parameter.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"count + 1".as_ptr(),
                    c"desc->ParameterCount()".as_ptr(),
                    &count.wrapping_add(1),
                    &CallDescriptor::ParameterCount(desc),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            37,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            let mut has_untagged_stack_param = false;
            let mut has_tagged_register_param = false;
            let mut max_tagged_stack_location: i32 = i32::MIN;
            let mut min_untagged_stack_location: i32 = i32::MAX;
            let mut i: usize = 1;
            while i < CallDescriptor::ParameterCount(desc) {
                // InputLocation i + 1, because target is the first input.
                let location = CallDescriptor::GetInputLocation(desc, i.wrapping_add(1));
                if CallDescriptor::GetParameterType(desc, i).IsTagged() {
                    if location.IsRegister() {
                        has_tagged_register_param = true;
                    } else {
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(location.IsCallerFrameSlot()),
                                expected_result: true,
                            };
                            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_9, Message);
                                    rt::temp!(t_12, basic_string<i8>);
                                    rt::temp!(t_11, AssertHelper);
                                    Message::ctor(t_9.p());
                                    let a_10 = t_9.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_11.p(),
                                        TestPartResult::kNonFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                            __size_: 51,
                                            _of: std::marker::PhantomData,
                                        },
                                        50,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_12.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"location.IsCallerFrameSlot()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_12.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_11.live(), a_10);
                                }
                            }
                        }
                        max_tagged_stack_location = max_tagged_stack_location.max(location.AsCallerFrameSlot());
                    }
                } else {
                    // !isTagged()
                    if location.IsCallerFrameSlot() {
                        has_untagged_stack_param = true;
                        min_untagged_stack_location = min_untagged_stack_location.min(location.AsCallerFrameSlot());
                    } else {
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(location.IsRegister()),
                                expected_result: true,
                            };
                            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_13, Message);
                                    rt::temp!(t_16, basic_string<i8>);
                                    rt::temp!(t_15, AssertHelper);
                                    Message::ctor(t_13.p());
                                    let a_14 = t_13.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_15.p(),
                                        TestPartResult::kNonFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                            __size_: 51,
                                            _of: std::marker::PhantomData,
                                        },
                                        60,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_16.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"location.IsRegister()".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_16.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_15.live(), a_14);
                                }
                            }
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            // There should never be a tagged parameter in a register and an untagged
            // parameter on the stack at the same time.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"false".as_ptr(),
                    c"has_tagged_register_param && has_untagged_stack_param".as_ptr(),
                    &false,
                    &(has_tagged_register_param && has_untagged_stack_param),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            66,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        max_tagged_stack_location < min_untagged_stack_location,
                    ),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_20, Message);
                        rt::temp!(t_23, basic_string<i8>);
                        rt::temp!(t_22, AssertHelper);
                        Message::ctor(t_20.p());
                        let a_21 = t_20.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_22.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            67,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_23.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"max_tagged_stack_location < min_untagged_stack_location".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_23.live()
                            }),
                        );
                        AssertHelper::op_assign(t_22.live(), a_21);
                    }
                }
            }
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCallDescriptorTest::ctor(this as *mut WasmCallDescriptorTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCallDescriptorTest_TestExternRefIsGrouped_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCallDescriptorTest_TestExternRefIsGrouped_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCallDescriptorTest_TestExternRefIsGrouped_Test_test_info_() {
    *WasmCallDescriptorTest_TestExternRefIsGrouped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f347);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCallDescriptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestExternRefIsGrouped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCallDescriptorTest(),
            SuiteApiResolver::<WasmCallDescriptorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<WasmCallDescriptorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_f347::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCallDescriptorTest_TestExternRefIsGrouped_Test>>(
                    TestFactoryImpl::<WasmCallDescriptorTest_TestExternRefIsGrouped_Test>::internal_new_e0132(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCallDescriptorTest_TestExternRefIsGrouped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCallDescriptorTest::dtor(this as *mut WasmCallDescriptorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest_Regress_1174500_Test {
    pub base: WasmCallDescriptorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptorTest_Regress_1174500_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCallDescriptorTest_Regress_1174500_Test),
    pub delete: unsafe fn(*mut WasmCallDescriptorTest_Regress_1174500_Test),
    pub SetUp: unsafe fn(*mut WasmCallDescriptorTest_Regress_1174500_Test),
    pub TearDown: unsafe fn(*mut WasmCallDescriptorTest_Regress_1174500_Test),
    pub TestBody: unsafe fn(*mut WasmCallDescriptorTest_Regress_1174500_Test),
    pub Setup: unsafe fn(*mut WasmCallDescriptorTest_Regress_1174500_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCallDescriptorTest_Regress_1174500_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCallDescriptorTest_Regress_1174500_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCallDescriptorTest_Regress_1174500_Test_vtable {
        destroy: WasmCallDescriptorTest_Regress_1174500_Test::dtor,
        delete: |p0| unsafe {
            WasmCallDescriptorTest_Regress_1174500_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCallDescriptorTest_Regress_1174500_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCallDescriptorTest_Regress_1174500_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Our test signature should have just enough params and returns to force
        // 1 param and 1 return to be allocated as stack slots. Use FP registers to
        // avoid interference with implicit parameters, like the Wasm Instance.
        let kParamRegisters = rt::len(kFpParamRegisters.p()) as i32;
        let kParams = rt::len(kFpParamRegisters.p()) as i32 + 1;
        let kReturnRegisters = rt::len(kFpReturnRegisters.p()) as i32;
        let kReturns = rt::len(kFpReturnRegisters.p()) as i32 + 1;
        rt::local!(
            types,
            [ValueType;
                (rt::len(kFpReturnRegisters.p()) as i32 + 1 + (rt::len(kFpParamRegisters.p()) as i32 + 1)) as usize]
        );
        rt::construct_array(types as *mut ValueType, rt::len(types), |e_1| *e_1 = ValueType::new());
        // One S128 return slot which shouldn't be padded unless the arguments area
        // of the frame requires it.
        for i in 0..kReturnRegisters {
            *(types as *mut ValueType).offset(i as isize) = kWasmF32.to_ValueType();
        }
        (*types)[2] = kWasmS128.to_ValueType();
        // One F32 parameter slot to misalign the parameter area.
        for i in 0..kParamRegisters {
            *(types as *mut ValueType).offset(kReturns.wrapping_add(i) as isize) = kWasmF32.to_ValueType();
        }
        (*types)[9] = kWasmF32.to_ValueType();
        let sig = Signature::<ValueType>::new(kReturns as usize, kParams as usize, types as *const ValueType);
        let desc = GetWasmCallDescriptor_ValueType(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            &raw const sig,
            kWasmFunction,
            false,
        );
        // Get the location of our stack parameter slot. Skip the implicit Wasm
        // instance parameter.
        let last_param =
            CallDescriptor::GetInputLocation(desc, (rt::len(kFpParamRegisters.p()) as i32 + 1 + 1) as usize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(last_param.IsCallerFrameSlot()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"last_param.IsCallerFrameSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"MachineType::Float32()".as_ptr(),
                c"last_param.GetType()".as_ptr(),
                &MachineType::Float32(),
                &last_param.GetType(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"last_param.GetLocation()".as_ptr(),
                &-1,
                &last_param.GetLocation(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let return_location =
            CallDescriptor::GetReturnLocation(desc, (rt::len(kFpReturnRegisters.p()) as i32 + 1 - 1) as usize);
        // The stack return slot should be right above our last parameter, and any
        // argument padding slots. The return slot itself should not be padded.
        let padding: i32 = 0;
        let first_return_slot: i32 = (-1i32).wrapping_sub(padding.wrapping_add(1));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(return_location.IsCallerFrameSlot()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"return_location.IsCallerFrameSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_MachineType_MachineType(
                &raw mut gtest_ar,
                c"MachineType::Simd128()".as_ptr(),
                c"return_location.GetType()".as_ptr(),
                &MachineType::Simd128(),
                &return_location.GetType(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"first_return_slot".as_ptr(),
                c"return_location.GetLocation()".as_ptr(),
                &raw const first_return_slot,
                &return_location.GetLocation(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCallDescriptorTest::ctor(this as *mut WasmCallDescriptorTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCallDescriptorTest_Regress_1174500_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCallDescriptorTest_Regress_1174500_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCallDescriptorTest_Regress_1174500_Test_test_info_() {
    *WasmCallDescriptorTest_Regress_1174500_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCallDescriptorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress_1174500".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCallDescriptorTest(),
            SuiteApiResolver::<WasmCallDescriptorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<WasmCallDescriptorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_f5ac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCallDescriptorTest_Regress_1174500_Test>>(
                    TestFactoryImpl::<WasmCallDescriptorTest_Regress_1174500_Test>::internal_new_b1789(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCallDescriptorTest_Regress_1174500_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCallDescriptorTest::dtor(this as *mut WasmCallDescriptorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeCheckConfigTest_EqualityAndHash_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeCheckConfigTest_EqualityAndHash_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTypeCheckConfigTest_EqualityAndHash_Test),
    pub delete: unsafe fn(*mut WasmTypeCheckConfigTest_EqualityAndHash_Test),
    pub SetUp: unsafe fn(*mut WasmTypeCheckConfigTest_EqualityAndHash_Test),
    pub TearDown: unsafe fn(*mut WasmTypeCheckConfigTest_EqualityAndHash_Test),
    pub TestBody: unsafe fn(*mut WasmTypeCheckConfigTest_EqualityAndHash_Test),
    pub Setup: unsafe fn(*mut WasmTypeCheckConfigTest_EqualityAndHash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTypeCheckConfigTest_EqualityAndHash_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTypeCheckConfigTest_EqualityAndHash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTypeCheckConfigTest_EqualityAndHash_Test_vtable {
        destroy: WasmTypeCheckConfigTest_EqualityAndHash_Test::dtor,
        delete: |p0| unsafe {
            WasmTypeCheckConfigTest_EqualityAndHash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTypeCheckConfigTest_EqualityAndHash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTypeCheckConfigTest_EqualityAndHash_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let c1 = WasmTypeCheckConfig {
            from: kWasmAnyRef.base.to_ValueType(),
            to: kWasmFuncRef.base.to_ValueType(),
            exactness: kMayBeSubtype,
        };
        let c2 = WasmTypeCheckConfig {
            from: kWasmAnyRef.base.to_ValueType(),
            to: kWasmFuncRef.base.to_ValueType(),
            exactness: kMayBeSubtype,
        };
        let c_diff_from = WasmTypeCheckConfig {
            from: kWasmExternRef.base.to_ValueType(),
            to: kWasmFuncRef.base.to_ValueType(),
            exactness: kMayBeSubtype,
        };
        let c_diff_from_no_i31 = WasmTypeCheckConfig {
            from: kWasmAnyRef.AsNonI31().base.to_ValueType(),
            to: kWasmFuncRef.base.to_ValueType(),
            exactness: kMayBeSubtype,
        };
        let c_diff_to = WasmTypeCheckConfig {
            from: kWasmAnyRef.base.to_ValueType(),
            to: kWasmEqRef.base.to_ValueType(),
            exactness: kMayBeSubtype,
        };
        let c_diff_exact1 = WasmTypeCheckConfig {
            from: kWasmAnyRef.base.to_ValueType(),
            to: kWasmFuncRef.base.to_ValueType(),
            exactness: kExactMatchOnly,
        };
        let c_diff_exact2 = WasmTypeCheckConfig {
            from: kWasmAnyRef.base.to_ValueType(),
            to: kWasmFuncRef.base.to_ValueType(),
            exactness: kExactMatchLastSupertype,
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_37ff(&raw mut gtest_ar, c"c1".as_ptr(), c"c2".as_ptr(), &raw const c1, &raw const c2);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c2)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c2),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_fcc2(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_from".as_ptr(),
                &raw const c1,
                &raw const c_diff_from,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_from)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_from),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_fcc2(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_from_no_i31".as_ptr(),
                &raw const c1,
                &raw const c_diff_from_no_i31,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_from_no_i31)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_from_no_i31),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_fcc2(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_to".as_ptr(),
                &raw const c1,
                &raw const c_diff_to,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_to)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_to),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_fcc2(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_exact1".as_ptr(),
                &raw const c1,
                &raw const c_diff_exact1,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_exact1)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_exact1),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_fcc2(
                &raw mut gtest_ar,
                c"c1".as_ptr(),
                c"c_diff_exact2".as_ptr(),
                &raw const c1,
                &raw const c_diff_exact2,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(c1)".as_ptr(),
                c"hash_value(c_diff_exact2)".as_ptr(),
                &hash_value(&raw const c1),
                &hash_value(&raw const c_diff_exact2),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_fcc2(
                &raw mut gtest_ar,
                c"c_diff_exact1".as_ptr(),
                c"c_diff_exact2".as_ptr(),
                &raw const c_diff_exact1,
                &raw const c_diff_exact2,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"hash_value(c_diff_exact1)".as_ptr(),
                c"hash_value(c_diff_exact2)".as_ptr(),
                &hash_value(&raw const c_diff_exact1),
                &hash_value(&raw const c_diff_exact2),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const WasmTypeCheckConfigTest_EqualityAndHash_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTypeCheckConfigTest_EqualityAndHash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTypeCheckConfigTest_EqualityAndHash_Test_test_info_() {
    *WasmTypeCheckConfigTest_EqualityAndHash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1e1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTypeCheckConfigTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EqualityAndHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-compiler-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_e1e1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTypeCheckConfigTest_EqualityAndHash_Test>>(
                    TestFactoryImpl::<WasmTypeCheckConfigTest_EqualityAndHash_Test>::internal_new_0ee5f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTypeCheckConfigTest_EqualityAndHash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
