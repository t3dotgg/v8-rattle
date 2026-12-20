// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536271629-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrSloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest,
    UniquePtrSloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_lt};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::{contexts, objects};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

pub unsafe fn get_function(
    context: Local<Context>,
    global: Local<Object>,
    name: Local<String>,
) -> DirectHandle<JSFunction> {
    cast::<DirectHandle<objects::Object>, DirectHandle<JSFunction>, JSFunction, objects::Object>(
        Utils::open_direct_handle_data(Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const global),
            context,
            Local::<Value>::from_local(name),
        ))) as *const Data),
    )
}

/// A SharedFunctionInfo whose ScopeInfo says that the parameters are not simple
/// must never end up on the mapped arguments path: the arguments object would be
/// allocated with the strict arguments map and then be given the larger fast
/// aliased arguments map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function nonSimple(a, b = 0) { var g = () => a; return arguments[0]; }function duplicate(a, a) { var g = () => a; return arguments[0]; }nonSimple(1, 2);duplicate(1, 2);".as_ptr());
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        let non_simple = get_function(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), global, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"nonSimple".as_ptr()));
        let duplicate = get_function(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), global, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"duplicate".as_ptr()));
        let non_simple_scope_info = DirectHandle::<ScopeInfo>::with_object(SharedFunctionInfo::scope_info(JSFunction::shared(non_simple.arrow().arrow().arrow()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        check!(
            !ScopeInfo::has_simple_parameters(non_simple_scope_info.arrow().arrow().arrow()),
            c"!non_simple_scope_info->HasSimpleParameters()"
        );
        check!(
            ScopeInfo::has_simple_parameters(
                SharedFunctionInfo::scope_info(JSFunction::shared(duplicate.arrow().arrow().arrow()).arrow()).arrow()
            ),
            c"duplicate->shared()->scope_info()->HasSimpleParameters()"
        );
        check!(
            SharedFunctionInfo::has_duplicate_parameters(JSFunction::shared(duplicate.arrow().arrow().arrow()).arrow()),
            c"duplicate->shared()->has_duplicate_parameters()"
        );
        // Emulate the incompatible ScopeInfo that a mismatched code cache can install
        // on an otherwise simple-parameter function.
        SharedFunctionInfo::set_scope_info(
            JSFunction::shared(duplicate.arrow().arrow().arrow()).arrow(),
            non_simple_scope_info.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"RunJS(\"duplicate(1, 2)\")".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::run_js(
                                    this as *mut WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                    c"duplicate(1, 2)".as_ptr(),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                        58,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SloppyArgumentsScopeInfoTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"MappedArgumentsWithNonSimpleScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrSloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest>>(TestFactoryImplVtable::<SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest>::new_sloppy_arguments_scope_info_test_mapped_arguments_with_non_simple_scope_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_MAPPED_ARGUMENTS_WITH_NON_SIMPLE_SCOPE_INFO_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // A SharedFunctionInfo whose ScopeInfo says that the parameters are not simple
        // must never end up on the mapped arguments path: the arguments object would be
        // allocated with the strict arguments map and then be given the larger fast
        // aliased arguments map.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest),
    pub delete: unsafe fn(*mut SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest),
    pub set_up: unsafe fn(*mut SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest),
    pub tear_down: unsafe fn(*mut SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest),
    pub test_body: unsafe fn(*mut SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest),
    pub setup: unsafe fn(
        *mut SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_MAPPED_ARGUMENTS_WITH_NON_SIMPLE_SCOPE_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTestVtable {
        destroy: SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest::destroy,
        delete: |p0| unsafe {
            SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The mapped arguments path allocates with the sloppy arguments map and then
/// installs the fast aliased arguments map, so the two must have the same
/// instance size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Isolate::raw_native_context(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let sloppy_size = Map::instance_size(
            contexts::Context::sloppy_arguments_map(context.arrow() as *const contexts::Context).arrow(),
        );
        check_eq!(
            sloppy_size,
            Map::instance_size(
                contexts::Context::fast_aliased_arguments_map(context.arrow() as *const contexts::Context).arrow()
            ),
            c"sloppy_size == context->fast_aliased_arguments_map()->instance_size()"
        );
        check_eq!(
            sloppy_size,
            Map::instance_size(
                contexts::Context::slow_aliased_arguments_map(context.arrow() as *const contexts::Context).arrow()
            ),
            c"sloppy_size == context->slow_aliased_arguments_map()->instance_size()"
        );
        check_lt!(
            Map::instance_size(
                contexts::Context::strict_arguments_map(context.arrow() as *const contexts::Context).arrow()
            ),
            sloppy_size,
            c"context->strict_arguments_map()->instance_size() < sloppy_size"
        );
    }
}

pub static SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sloppy_arguments_scope_info_test_arguments_map_instance_sizes_test_test_info() {
    *SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"SloppyArgumentsScopeInfoTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ArgumentsMapInstanceSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/regress/regress-536271629-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrSloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest>,
                >(TestFactoryImplVtable::<
                    SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest,
                >::new_sloppy_arguments_scope_info_test_arguments_map_instance_sizes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // The mapped arguments path allocates with the sloppy arguments map and then
        // installs the fast aliased arguments map, so the two must have the same
        // instance size.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTestVtable {
    pub destroy: unsafe fn(*mut SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest),
    pub delete: unsafe fn(*mut SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest),
    pub set_up: unsafe fn(*mut SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest),
    pub tear_down: unsafe fn(*mut SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest),
    pub test_body: unsafe fn(*mut SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest),
    pub setup:
        unsafe fn(*mut SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_VTABLE: rt::Const<(
    rt::VTable<SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTestVtable {
        destroy: SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest::destroy,
        delete: |p0| unsafe {
            SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
