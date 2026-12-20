// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536271629-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Object, Local_String_, Local_Value, MaybeLocal_Value,
};
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_JSFunction, DirectHandle_ScopeInfo};
use crate::src::objects::casting::Cast_JSFunction_Object_DirectHandle;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_a158_712_5a158, make_unique_a2b6, unique_ptr_2b42, unique_ptr_6aa9, unique_ptr_DeathTest,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub unsafe fn GetFunction(
    context: Local_Context,
    global: Local_Object,
    name: Local_String_,
) -> DirectHandle_JSFunction {
    Cast_JSFunction_Object_DirectHandle(
        Utils::OpenDirectHandle_Data_ptr(
            Local_Value::op_deref(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const global),
                context,
                Local_Value::new_String_(name),
            ))) as *const Data,
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_vtable {
    pub destroy: unsafe fn(*mut SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test),
    pub delete: unsafe fn(*mut SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test),
    pub SetUp: unsafe fn(*mut SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test),
    pub TearDown: unsafe fn(*mut SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test),
    pub TestBody: unsafe fn(*mut SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test),
    pub Setup: unsafe fn(
        *mut SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_VTABLE: rt::Const<(
    rt::VTable<SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_vtable {
        destroy: SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test::dtor,
        delete: |p0| unsafe {
            SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"function nonSimple(a, b = 0) { var g = () => a; return arguments[0]; }function duplicate(a, a) { var g = () => a; return arguments[0]; }nonSimple(1, 2);duplicate(1, 2);".as_ptr());
        let global =
            Context::Global(Local_Context::op_arrow(&TestWithContext::context(this as *const TestWithContext)));
        let non_simple = GetFunction(
            TestWithContext::context(this as *const TestWithContext),
            global,
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"nonSimple".as_ptr()),
        );
        let duplicate = GetFunction(
            TestWithContext::context(this as *const TestWithContext),
            global,
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"duplicate".as_ptr()),
        );
        let non_simple_scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            SharedFunctionInfo::scope_info(JSFunction::shared(non_simple.op_arrow().op_arrow().op_arrow()).op_arrow()),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        rt::check!(
            !ScopeInfo::HasSimpleParameters(non_simple_scope_info.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!non_simple_scope_info->HasSimpleParameters()"
        );
        rt::check!(
            ScopeInfo::HasSimpleParameters(
                SharedFunctionInfo::scope_info(
                    JSFunction::shared(duplicate.op_arrow().op_arrow().op_arrow()).op_arrow()
                )
                .op_arrow()
            ),
            V8_Fatal,
            c"duplicate->shared()->scope_info()->HasSimpleParameters()"
        );
        rt::check!(
            SharedFunctionInfo::has_duplicate_parameters(
                JSFunction::shared(duplicate.op_arrow().op_arrow().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"duplicate->shared()->has_duplicate_parameters()"
        );
        // Emulate the incompatible ScopeInfo that a mismatched code cache can install
        // on an otherwise simple-parameter function.
        SharedFunctionInfo::SetScopeInfo(
            JSFunction::shared(duplicate.op_arrow().op_arrow().op_arrow()).op_arrow(),
            non_simple_scope_info.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"RunJS(\"duplicate(1, 2)\")".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                        58,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"duplicate(1, 2)".as_ptr());
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                        58,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_test_info_() {
    *SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2b42);
        string::ctor_0(t_1.p(), c"SloppyArgumentsScopeInfoTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MappedArgumentsWithNonSimpleScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_2b42::release({
                *t_4.p() = __Cr_make_unique_a158_712_5a158();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_vtable {
    pub destroy: unsafe fn(*mut SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test),
    pub delete: unsafe fn(*mut SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test),
    pub SetUp: unsafe fn(*mut SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test),
    pub TearDown: unsafe fn(*mut SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test),
    pub TestBody: unsafe fn(*mut SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test),
    pub Setup: unsafe fn(
        *mut SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_VTABLE: rt::Const<(
    rt::VTable<SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_vtable {
        destroy: SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test::dtor,
        delete: |p0| unsafe {
            SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let context = Isolate::raw_native_context(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let sloppy_size = Map::instance_size(
            crate::src::objects::contexts::Context::sloppy_arguments_map(
                context.op_arrow() as *const crate::src::objects::contexts::Context
            )
            .op_arrow(),
        );
        let _cmp = CmpEQImpl_i32_i32(
            sloppy_size,
            Map::instance_size(
                crate::src::objects::contexts::Context::fast_aliased_arguments_map(
                    context.op_arrow() as *const crate::src::objects::contexts::Context
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"sloppy_size == context->fast_aliased_arguments_map()->instance_size()");
        let _cmp = CmpEQImpl_i32_i32(
            sloppy_size,
            Map::instance_size(
                crate::src::objects::contexts::Context::slow_aliased_arguments_map(
                    context.op_arrow() as *const crate::src::objects::contexts::Context
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"sloppy_size == context->slow_aliased_arguments_map()->instance_size()");
        let _cmp = CmpLTImpl_i32_i32(
            Map::instance_size(
                crate::src::objects::contexts::Context::strict_arguments_map(
                    context.op_arrow() as *const crate::src::objects::contexts::Context
                )
                .op_arrow(),
            ),
            sloppy_size,
        );
        rt::check!(_cmp, V8_Fatal, c"context->strict_arguments_map()->instance_size() < sloppy_size");
    }
}

pub static SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_test_info_() {
    *SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6aa9);
        string::ctor_0(t_1.p(), c"SloppyArgumentsScopeInfoTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArgumentsMapInstanceSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_6aa9::release({
                *t_4.p() = make_unique_a2b6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
