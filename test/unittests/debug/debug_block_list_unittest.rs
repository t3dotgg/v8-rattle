// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-block-list-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::globals::FUNCTION_SCOPE;
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_DebugScriptScope, optional_DebugScriptScope};
use crate::src::debug::debug_block_list::{CalculateScopeBlockList, EnsureLocalsBlockList};
use crate::src::debug::debug_scope_info::{DebugScriptScope, EnsureDebugScriptScopeInfo, FindClosureScope_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_DebugScriptScopeInfo, DirectHandle_Object, DirectHandle_ScopeInfo, DirectHandle_Script,
    DirectHandle_SharedFunctionInfo, DirectHandle_StringSet, DirectHandle_String_,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140,
};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::{
    Cast_JSFunction_Object_DirectHandle, Cast_Script_HeapObject_Tagged, Cast_StringSet_99a6,
};
use crate::src::objects::hash_table::HashTableBase;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::IsStringSet_Tagged_HeapObject;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string_set::StringSet;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_0fe2, make_unique_3c42, make_unique_43df, make_unique_545b, make_unique_5b6b, make_unique_8952,
    make_unique_df77, unique_ptr_6a5e, unique_ptr_733d, unique_ptr_9819, unique_ptr_a024, unique_ptr_b574,
    unique_ptr_c94a, unique_ptr_d73f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_DebugBlockListTest, SuiteApiResolver_DebugBlockListTest,
};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest),
    pub delete: unsafe fn(*mut DebugBlockListTest),
    pub SetUp: unsafe fn(*mut DebugBlockListTest),
    pub TearDown: unsafe fn(*mut DebugBlockListTest),
    pub TestBody: unsafe fn(*mut DebugBlockListTest),
    pub Setup: unsafe fn(*mut DebugBlockListTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_VTABLE: rt::Const<(rt::VTable<DebugBlockListTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugBlockListTest_vtable {
            destroy: DebugBlockListTest::dtor,
            delete: |p0| unsafe {
                DebugBlockListTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DebugBlockListTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const DebugBlockListTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }

    #[inline]
    pub unsafe fn GetSharedFunctionInfo(this: *mut Self, name: *const i8) -> DirectHandle_SharedFunctionInfo {
        let val = DirectHandle_Object::new_Object(TestWithNativeContext::RunJS_Object(
            this as *mut TestWithNativeContext,
            name,
        ));
        let func = Cast_JSFunction_Object_DirectHandle(val, SourceLocation::CurrentIfDebug());
        direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
            JSFunction::shared(func.op_arrow().op_arrow().op_arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        )
    }

    #[inline]
    pub unsafe fn HasInBlockList(this: *mut Self, blocklist: DirectHandle_StringSet, name: *const i8) -> bool {
        let str_ = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            string_view::__Cr_new_i8_ptr_1bb49(name),
        ));
        StringSet::Has(
            blocklist.op_arrow().op_arrow().op_arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            str_,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test),
    pub delete: unsafe fn(*mut DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test),
    pub SetUp: unsafe fn(*mut DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test),
    pub TearDown: unsafe fn(*mut DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test),
    pub TestBody: unsafe fn(*mut DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_vtable {
        destroy: DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            &raw const DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function f(a) {\n      let local = 1;\n      return a + local;\n    }\n    function empty() {}\n    var arrow = () => {};\n  ".as_ptr());
        let sfi = DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"f".as_ptr());
        let blocklist =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"blocklist->NumberOfElements()".as_ptr(),
                c"3u".as_ptr(),
                &HashTableBase::NumberOfElements(&raw const (*blocklist.op_arrow().op_arrow()).base.base),
                &3,
            );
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
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(blocklist),
                    c"a".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        50,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(blocklist, \"a\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(blocklist),
                    c"local".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(blocklist, \"local\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(blocklist),
                    c"this".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(blocklist, \"this\")".as_ptr(),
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
        let empty_sfi = DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"empty".as_ptr());
        let empty_bl =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), empty_sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"empty_bl->NumberOfElements()".as_ptr(),
                c"1u".as_ptr(),
                &HashTableBase::NumberOfElements(&raw const (*empty_bl.op_arrow().op_arrow()).base.base),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(empty_bl),
                    c"this".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        57,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(empty_bl, \"this\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let arrow_sfi = DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"arrow".as_ptr());
        let arrow_bl =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), arrow_sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"arrow_bl->NumberOfElements()".as_ptr(),
                c"0u".as_ptr(),
                &HashTableBase::NumberOfElements(&raw const (*arrow_bl.op_arrow().op_arrow()).base.base),
                &0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(arrow_bl),
                    c"this".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        62,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(arrow_bl, \"this\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_test_info_() {
    *DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a5e);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TopLevelFunctionCollectsOwnStackLocals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_6a5e::release({
                *t_4.p() = make_unique_0fe2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_TopLevelFunctionCollectsOwnStackLocals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test),
    pub delete: unsafe fn(*mut DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test),
    pub SetUp: unsafe fn(*mut DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test),
    pub TearDown: unsafe fn(*mut DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test),
    pub TestBody: unsafe fn(*mut DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_vtable {
        destroy: DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            &raw const DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function outer(param_stack, param_ctx) {\n      let stack_let = 1;\n      var stack_var = 2;\n      let ctx_let = 3;\n      return function inner(inner_stack) {\n        return param_ctx + ctx_let + inner_stack;\n      };\n    }\n    var inner_fn = outer(10, 20);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let inner_bl =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_bl),
                    c"inner_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        81,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_bl, \"inner_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_bl),
                    c"param_stack".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        82,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_bl, \"param_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let outer_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(
                SharedFunctionInfo::scope_info(inner_sfi.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_outer_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            outer_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_outer_bl.base)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        88,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_outer_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        let outer_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_outer_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"param_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        93,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"param_stack\")".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"stack_let".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        94,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"stack_let\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"stack_var".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        95,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"stack_var\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"param_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        99,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"param_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"ctx_let".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        100,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"ctx_let\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
    }
}

pub static DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_test_info_() {
    *DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d73f);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectsStackAllocatedLocalsAndParametersFromOuter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_d73f::release({
                *t_4.p() = make_unique_5b6b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_CollectsStackAllocatedLocalsAndParametersFromOuter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test),
    pub delete: unsafe fn(*mut DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test),
    pub SetUp: unsafe fn(*mut DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test),
    pub TearDown: unsafe fn(*mut DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test),
    pub TestBody: unsafe fn(*mut DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_vtable {
        destroy: DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            &raw const DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function grandOuter(go_stack, go_ctx) {\n      let go_local = 1;\n      return function middle(mid_stack, mid_ctx) {\n        let mid_local = 2;\n        {\n          let block_stack = 3;\n          let block_ctx = 4;\n          return function inner(in_stack) {\n            return go_ctx + mid_ctx + block_ctx + in_stack;\n          };\n        }\n      };\n    }\n    var inner_fn = grandOuter(1, 2)(3, 4);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let inner_blocklist =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"in_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        127,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"in_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"block_stack".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"block_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"block_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        129,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"block_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // 2. `block`'s ScopeInfo is `inner->scope_info()->OuterScopeInfo()`.
        // Its blocklist covers [block, middle) -> `block_stack`.
        let block_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(
                SharedFunctionInfo::scope_info(inner_sfi.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_block_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            block_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_block_bl.base)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_block_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        let block_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_block_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    block_bl,
                    c"block_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        139,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"block_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    block_bl,
                    c"block_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        140,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"block_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    block_bl,
                    c"mid_stack".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        141,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"mid_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // 3. `middle`'s ScopeInfo is `block_scope_info->OuterScopeInfo()`.
        // Its blocklist covers [middle, grandOuter) -> `mid_stack` and `mid_local`.
        let mid_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(block_scope_info.op_arrow().op_arrow().op_arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_mid_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            mid_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_mid_bl.base)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        149,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_mid_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        let mid_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_mid_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    mid_bl,
                    c"mid_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        151,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"mid_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    mid_bl,
                    c"mid_local".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        152,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"mid_local\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    mid_bl,
                    c"mid_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        153,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"mid_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    mid_bl,
                    c"go_stack".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        154,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"go_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        // 4. `grandOuter`'s ScopeInfo is `mid_scope_info->OuterScopeInfo()`.
        // Its blocklist covers [grandOuter, script) -> `go_stack` and `go_local`.
        let go_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(mid_scope_info.op_arrow().op_arrow().op_arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_go_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            go_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_go_bl.base)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        162,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_go_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
                return;
            }
        }
        let go_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_go_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    go_bl,
                    c"go_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        164,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(go_bl, \"go_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    go_bl,
                    c"go_local".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        165,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(go_bl, \"go_local\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    go_bl,
                    c"go_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        166,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(go_bl, \"go_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub static DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_test_info_() {
    *DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a024);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitsBlockListsAcrossMultipleContextBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_a024::release({
                *t_4.p() = make_unique_8952();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_SplitsBlockListsAcrossMultipleContextBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test),
    pub delete: unsafe fn(*mut DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test),
    pub SetUp: unsafe fn(*mut DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test),
    pub TearDown: unsafe fn(*mut DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test),
    pub TestBody: unsafe fn(*mut DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_vtable {
        destroy: DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            &raw const DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function outer(outer_ctx) {\n      let outer_stack = 1;\n      function middleNoContext(mid_stack) {\n        let mid_local = 2;\n        {\n          let block_stack = 3;\n          return function inner(in_stack) {\n            return outer_ctx + in_stack;\n          };\n        }\n      }\n      return middleNoContext(10);\n    }\n    var inner_fn = outer(42);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let inner_blocklist =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"in_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        195,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"in_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"block_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        196,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"block_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"mid_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        197,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"mid_stack\")".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"mid_local".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        198,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"mid_local\")".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"outer_stack".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        199,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"outer_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(inner_blocklist),
                    c"outer_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        200,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"outer_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        // `outer`'s blocklist [outer, script) contains `outer_stack`.
        let outer_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(
                SharedFunctionInfo::scope_info(inner_sfi.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_outer_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            outer_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_outer_bl.base)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        207,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_outer_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        let outer_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_outer_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"outer_stack".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        209,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"outer_stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    outer_bl,
                    c"outer_ctx".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        210,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"outer_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_test_info_() {
    *DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_733d);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccumulatesThroughNonContextAllocatingScopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_733d::release({
                *t_4.p() = make_unique_545b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_AccumulatesThroughNonContextAllocatingScopes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_CachesResultOnSubsequentCalls_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_CachesResultOnSubsequentCalls_Test_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest_CachesResultOnSubsequentCalls_Test),
    pub delete: unsafe fn(*mut DebugBlockListTest_CachesResultOnSubsequentCalls_Test),
    pub SetUp: unsafe fn(*mut DebugBlockListTest_CachesResultOnSubsequentCalls_Test),
    pub TearDown: unsafe fn(*mut DebugBlockListTest_CachesResultOnSubsequentCalls_Test),
    pub TestBody: unsafe fn(*mut DebugBlockListTest_CachesResultOnSubsequentCalls_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_CachesResultOnSubsequentCalls_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_CachesResultOnSubsequentCalls_Test_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTest_CachesResultOnSubsequentCalls_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_CachesResultOnSubsequentCalls_Test_vtable {
        destroy: DebugBlockListTest_CachesResultOnSubsequentCalls_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_CachesResultOnSubsequentCalls_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugBlockListTest_CachesResultOnSubsequentCalls_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_CachesResultOnSubsequentCalls_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            &raw const DebugBlockListTest_CachesResultOnSubsequentCalls_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function outer(a) {\n      let b = 1;\n      return function inner() { return a; };\n    }\n    var inner_fn = outer(1);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let first =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        let second =
            EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_StringSet_62c6(
                &raw mut gtest_ar,
                c"*first".as_ptr(),
                c"*second".as_ptr(),
                &first.op_deref(),
                &second.op_deref(),
            );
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
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DebugBlockListTest_CachesResultOnSubsequentCalls_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_CachesResultOnSubsequentCalls_Test_test_info_() {
    *DebugBlockListTest_CachesResultOnSubsequentCalls_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9819);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachesResultOnSubsequentCalls".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                213,
            ),
            unique_ptr_9819::release({
                *t_4.p() = make_unique_43df();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_CachesResultOnSubsequentCalls_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_vtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test),
    pub delete: unsafe fn(*mut DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test),
    pub SetUp: unsafe fn(*mut DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test),
    pub TearDown: unsafe fn(*mut DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test),
    pub TestBody: unsafe fn(*mut DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_vtable {
        destroy: DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            &raw const DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function f() {\n      let a = 42;\n      let b = 21;\n      () => b;\n      {\n        const c = 'foo';\n      }\n      return function g() {};\n    }\n    var g_fn = f();\n  ".as_ptr());
        let g_sfi = DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"g_fn".as_ptr());
        let g_bl = EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), g_sfi);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(g_bl),
                    c"a".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        245,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(g_bl),
                    c"b".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        246,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(g_bl),
                    c"c".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        247,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let f_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(
                SharedFunctionInfo::scope_info(g_sfi.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_f_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            f_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_f_bl.base)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        253,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_f_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        let f_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_f_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    f_bl,
                    c"a".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        255,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"a\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    f_bl,
                    c"b".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        256,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    f_bl,
                    c"c".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        257,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_test_info_() {
    *DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c94a);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SiblingInnerBlockNotIncludedInBlockLists".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_c94a::release({
                *t_4.p() = make_unique_3c42();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_SiblingInnerBlockNotIncludedInBlockLists_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test {
    pub base: DebugBlockListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_vtable {
    pub destroy:
        unsafe fn(*mut DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test),
    pub delete:
        unsafe fn(*mut DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test),
    pub SetUp:
        unsafe fn(*mut DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test),
    pub TearDown:
        unsafe fn(*mut DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test),
    pub TestBody:
        unsafe fn(*mut DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test),
    pub Setup: unsafe fn(
        *mut DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_vtable {
        destroy: DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test::dtor,
        delete: |p0| unsafe {
            DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DebugBlockListTest::ctor(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) = &raw const DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"\n    function f() {\n      let a = 42;\n      let b = 21;\n      () => b;\n      {\n        const c = 'foo';\n        return function g() {};\n      }\n    }\n    var g_fn = f();\n  ".as_ptr());
        let g_sfi = DebugBlockListTest::GetSharedFunctionInfo(this as *mut DebugBlockListTest, c"g_fn".as_ptr());
        let g_bl = EnsureLocalsBlockList(TestWithNativeContext::isolate(this as *const TestWithNativeContext), g_sfi);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(g_bl),
                    c"c".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        281,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"c\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(g_bl),
                    c"a".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        282,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(g_bl),
                    c"b".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        283,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // `f`'s blocklist [f, script) contains `a`, and must NOT contain `c` from
        // the inner block.
        let f_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            ScopeInfo::OuterScopeInfo(
                SharedFunctionInfo::scope_info(g_sfi.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_f_bl = Isolate::LocalsBlockListCacheGet(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            f_scope_info,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsStringSet_Tagged_HeapObject(maybe_f_bl.base)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        291,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_f_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        let f_bl = DirectHandle_StringSet::new_Tagged_StringSet(
            Cast_StringSet_99a6(maybe_f_bl, SourceLocation::CurrentIfDebug()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    f_bl,
                    c"a".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        293,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"a\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    f_bl,
                    c"b".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        294,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    f_bl,
                    c"c".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        295,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Verify `CalculateScopeBlockList` on the inner block scope directly.
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(g_sfi.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let debug_scope_info =
            EnsureDebugScriptScopeInfo(TestWithNativeContext::isolate(this as *const TestWithNativeContext), script);
        let mut g_scope = FindClosureScope_i32(
            DirectHandle_DebugScriptScopeInfo::new_DebugScriptScopeInfo(debug_scope_info),
            SharedFunctionInfo::StartPosition(g_sfi.op_arrow().op_arrow().op_arrow()),
            SharedFunctionInfo::EndPosition(g_sfi.op_arrow().op_arrow().op_arrow()),
            FUNCTION_SCOPE,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(__optional_storage_base_DebugScriptScope::has_value(
                    &raw const g_scope.base.base.base.base.base,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        304,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_scope.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        let mut inner_block_scope = DebugScriptScope::parent(optional_DebugScriptScope::op_arrow(&raw mut g_scope));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(__optional_storage_base_DebugScriptScope::has_value(
                    &raw const inner_block_scope.base.base.base.base.base,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        306,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_block_scope.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugScriptScope::needs_context(
                    optional_DebugScriptScope::op_arrow(&raw mut inner_block_scope),
                )),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        307,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_block_scope->needs_context()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        let block_bl = CalculateScopeBlockList(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            *optional_DebugScriptScope::op_deref(&raw mut inner_block_scope),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(block_bl),
                    c"c".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        311,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"c\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(block_bl),
                    c"a".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        312,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugBlockListTest::HasInBlockList(
                    this as *mut DebugBlockListTest,
                    DirectHandle_StringSet::new_StringSet(block_bl),
                    c"b".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        313,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_test_info_()
 {
    *DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test_test_info_
        .start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b574);
        string::ctor_0(t_1.p(), c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            GetTypeId_DebugBlockListTest(),
            SuiteApiResolver_DebugBlockListTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver_DebugBlockListTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_b574::release({
                *t_4.p() = make_unique_df77();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTest_EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugBlockListTest::dtor(this as *mut DebugBlockListTest); }
}
