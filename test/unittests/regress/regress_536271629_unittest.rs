// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536271629-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_2b42, unique_ptr_6aa9, unique_ptr_DeathTest};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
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
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub unsafe fn GetFunction(
    context: Local<Context>,
    global: Local<Object>,
    name: Local<String_>,
) -> DirectHandle<JSFunction> {
    internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, JSFunction>(
        Utils::OpenDirectHandle_Data_ptr(
            Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const global),
                context,
                Local::<Value>::new_T_373::<String_>(name),
            ))) as *const Data,
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    )
}

/// A SharedFunctionInfo whose ScopeInfo says that the parameters are not simple
/// must never end up on the mapped arguments path: the arguments object would be
/// allocated with the strict arguments map and then be given the larger fast
/// aliased arguments map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // A SharedFunctionInfo whose ScopeInfo says that the parameters are not simple
        // must never end up on the mapped arguments path: the arguments object would be
        // allocated with the strict arguments map and then be given the larger fast
        // aliased arguments map.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"function nonSimple(a, b = 0) { var g = () => a; return arguments[0]; }function duplicate(a, a) { var g = () => a; return arguments[0]; }nonSimple(1, 2);duplicate(1, 2);".as_ptr());
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        let non_simple = GetFunction(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            global,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"nonSimple".as_ptr(),
            ),
        );
        let duplicate = GetFunction(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            global,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"duplicate".as_ptr(),
            ),
        );
        let non_simple_scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::scope_info(
                JSFunction::shared(non_simple.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::check!(
            !ScopeInfo::HasSimpleParameters(
                non_simple_scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!non_simple_scope_info->HasSimpleParameters()"
        );
        rt::check!(
            ScopeInfo::HasSimpleParameters(
                SharedFunctionInfo::scope_info(
                    JSFunction::shared(duplicate.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                )
                .op_arrow()
            ),
            V8_Fatal,
            c"duplicate->shared()->scope_info()->HasSimpleParameters()"
        );
        rt::check!(
            SharedFunctionInfo::has_duplicate_parameters(
                JSFunction::shared(duplicate.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"duplicate->shared()->has_duplicate_parameters()"
        );
        // Emulate the incompatible ScopeInfo that a mismatched code cache can install
        // on an otherwise simple-parameter function.
        SharedFunctionInfo::SetScopeInfo(
            JSFunction::shared(duplicate.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            non_simple_scope_info.internal_op_deref_const_6bcd5(),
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                    c"duplicate(1, 2)".as_ptr(),
                                );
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
        string::ctor_0(t_1.p(), c"SloppyArgumentsScopeInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_2b42::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test>,
                >(TestFactoryImpl::<
                    SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test,
                >::internal_new_d426c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyArgumentsScopeInfoTest_MappedArgumentsWithNonSimpleScopeInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// The mapped arguments path allocates with the sloppy arguments map and then
/// installs the fast aliased arguments map, so the two must have the same
/// instance size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test_VTABLE.0.0.slots as *const rt::Table;
        // The mapped arguments path allocates with the sloppy arguments map and then
        // installs the fast aliased arguments map, so the two must have the same
        // instance size.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context =
            Isolate::raw_native_context(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let sloppy_size = Map::instance_size(
            crate::src::objects::contexts::Context::sloppy_arguments_map(
                context.op_arrow() as *const crate::src::objects::contexts::Context
            )
            .op_arrow(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            sloppy_size,
            Map::instance_size(
                crate::src::objects::contexts::Context::fast_aliased_arguments_map(
                    context.op_arrow() as *const crate::src::objects::contexts::Context
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"sloppy_size == context->fast_aliased_arguments_map()->instance_size()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
        string::ctor_0(t_1.p(), c"SloppyArgumentsScopeInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_6aa9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test>,
                >(TestFactoryImpl::<
                    SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test,
                >::internal_new_88de8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyArgumentsScopeInfoTest_ArgumentsMapInstanceSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
