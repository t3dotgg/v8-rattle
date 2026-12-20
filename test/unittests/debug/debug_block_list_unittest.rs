// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-block-list-unittest.cc

use crate::lib::memory::{
    UniquePtrDebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest,
    UniquePtrDebugBlockListTestCachesResultOnSubsequentCallsTest,
    UniquePtrDebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest,
    UniquePtrDebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest,
    UniquePtrDebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest,
    UniquePtrDebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest,
    UniquePtrDebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest, allocator, make_unique,
};
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::globals::ScopeType;
use crate::src::debug::debug_block_list::{calculate_scope_block_list, ensure_locals_block_list};
use crate::src::debug::debug_scope_info::{DebugScriptScope, ensure_debug_script_scope_info, find_closure_scope_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::hash_table::HashTableBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::{Object, is_string_set_heap_object};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_debug_block_list_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true_4, expect_false_3, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest {
    pub base: TestWithNativeContext,
}

impl DebugBlockListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(DEBUG_BLOCK_LIST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn get_shared_function_info(this: *mut Self, name: *const i8) -> DirectHandle<SharedFunctionInfo> {
        let val = DirectHandle::<Object>::from_handle(TestWithNativeContext::run_js(
            this as *mut TestWithNativeContext,
            name,
        ));
        let func = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(val);
        direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(func.arrow().arrow().arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        )
    }

    #[inline]
    pub unsafe fn has_in_block_list(this: *mut Self, blocklist: DirectHandle<StringSet>, name: *const i8) -> bool {
        let str_ = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            string_view::from_s(name),
        ));
        StringSet::has(
            blocklist.arrow().arrow().arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            str_,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTest),
    pub delete: unsafe fn(*mut DebugBlockListTest),
    pub set_up: unsafe fn(*mut DebugBlockListTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTest),
    pub test_body: unsafe fn(*mut DebugBlockListTest),
    pub setup: unsafe fn(*mut DebugBlockListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_VTABLE: rt::Const<(rt::VTable<DebugBlockListTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugBlockListTestVtable {
            destroy: DebugBlockListTest::destroy,
            delete: |p0| unsafe {
                DebugBlockListTest::destroy(p0);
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
pub struct DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function f(a) {\n      let local = 1;\n      return a + local;\n    }\n    function empty() {}\n    var arrow = () => {};\n  ".as_ptr());
        let sfi = DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"f".as_ptr());
        let blocklist =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"blocklist->NumberOfElements()".as_ptr(),
                c"3u".as_ptr(),
                &HashTableBase::number_of_elements(blocklist.arrow().arrow() as *const HashTableBase),
                &3,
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
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        49,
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
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(blocklist),
                        c"a".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        50,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(blocklist, \"a\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(blocklist),
                        c"local".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        51,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(blocklist, \"local\")".as_ptr(),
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
        expect_true_4!(
            DebugBlockListTest::has_in_block_list(
                this as *mut DebugBlockListTest,
                DirectHandle::<StringSet>::from_handle(blocklist),
                c"this".as_ptr()
            ),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(blocklist, \"this\")"
        );
        let empty_sfi =
            DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"empty".as_ptr());
        let empty_bl =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), empty_sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"empty_bl->NumberOfElements()".as_ptr(),
                c"1u".as_ptr(),
                &HashTableBase::number_of_elements(empty_bl.arrow().arrow() as *const HashTableBase),
                &1,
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
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        56,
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
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(empty_bl),
                        c"this".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        57,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(empty_bl, \"this\")".as_ptr(),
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
        let arrow_sfi =
            DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"arrow".as_ptr());
        let arrow_bl =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), arrow_sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"arrow_bl->NumberOfElements()".as_ptr(),
                c"0u".as_ptr(),
                &HashTableBase::number_of_elements(arrow_bl.arrow().arrow() as *const HashTableBase),
                &0,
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
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        61,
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
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(arrow_bl),
                        c"this".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        62,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(arrow_bl, \"this\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TopLevelFunctionCollectsOwnStackLocals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                37,
            ))
            .0,
            get_type_id_debug_block_list_test(),
            SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrDebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest>,
                        UniquePtrDebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest,
                    >(TestFactoryImpl::<
                        DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest,
                    >::new_debug_block_list_test_top_level_function_collects_own_stack_locals_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEBUG_BLOCK_LIST_TEST_TOP_LEVEL_FUNCTION_COLLECTS_OWN_STACK_LOCALS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest),
    pub delete: unsafe fn(*mut DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest),
    pub set_up: unsafe fn(*mut DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest),
    pub test_body: unsafe fn(*mut DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest),
    pub setup: unsafe fn(
        *mut DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_TOP_LEVEL_FUNCTION_COLLECTS_OWN_STACK_LOCALS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTestVtable {
        destroy: DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest::destroy,
        delete: |p0| unsafe {
            DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function outer(param_stack, param_ctx) {\n      let stack_let = 1;\n      var stack_var = 2;\n      let ctx_let = 3;\n      return function inner(inner_stack) {\n        return param_ctx + ctx_let + inner_stack;\n      };\n    }\n    var inner_fn = outer(10, 20);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let inner_bl =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_bl),
                        c"inner_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        81,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_bl, \"inner_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_bl),
                        c"param_stack".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        82,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_bl, \"param_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let outer_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(SharedFunctionInfo::scope_info(inner_sfi.arrow().arrow().arrow()).arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_outer_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            outer_scope_info,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string_set_heap_object(maybe_outer_bl.base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        88,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_outer_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let outer_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_outer_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        // Stack-allocated outer variables and parameters must be in outer's
        // blocklist.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"param_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        93,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"param_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"stack_let".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        94,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"stack_let\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"stack_var".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        95,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"stack_var\")".as_ptr(),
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
        // Context-allocated outer variables and parameters must not be in the
        // blocklist.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"param_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        99,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"param_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"ctx_let".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        100,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"ctx_let\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_collects_stack_allocated_locals_and_parameters_from_outer_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CollectsStackAllocatedLocalsAndParametersFromOuter".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 65)).0, get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 65), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 65), UniquePtrDebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest>, UniquePtrDebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest>(TestFactoryImpl::<DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest>::new_debug_block_list_test_collects_stack_allocated_locals_and_parameters_from_outer_test())).0) as *mut TestFactoryBase)
    };
}

impl DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest),
    pub delete: unsafe fn(*mut DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest),
    pub set_up: unsafe fn(*mut DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest),
    pub test_body: unsafe fn(*mut DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest),
    pub setup: unsafe fn(
        *mut DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTestVtable {
        destroy: DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest::destroy,
        delete: |p0| unsafe {
            DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function grandOuter(go_stack, go_ctx) {\n      let go_local = 1;\n      return function middle(mid_stack, mid_ctx) {\n        let mid_local = 2;\n        {\n          let block_stack = 3;\n          let block_ctx = 4;\n          return function inner(in_stack) {\n            return go_ctx + mid_ctx + block_ctx + in_stack;\n          };\n        }\n      };\n    }\n    var inner_fn = grandOuter(1, 2)(3, 4);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let inner_blocklist =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        // 1. `inner`'s blocklist covers [inner, block) -> `in_stack`.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"in_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        127,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"in_stack\")".as_ptr(),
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
        expect_false_3!(
            DebugBlockListTest::has_in_block_list(
                this as *mut DebugBlockListTest,
                DirectHandle::<StringSet>::from_handle(inner_blocklist),
                c"block_stack".as_ptr()
            ),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"block_stack\")"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"block_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        129,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"block_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 2. `block`'s ScopeInfo is `inner->scope_info()->OuterScopeInfo()`.
        // Its blocklist covers [block, middle) -> `block_stack`.
        let block_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(SharedFunctionInfo::scope_info(inner_sfi.arrow().arrow().arrow()).arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_block_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            block_scope_info,
        );
        assert_true_4!(
            is_string_set_heap_object(maybe_block_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_block_bl)"
        );
        let block_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_block_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        block_bl,
                        c"block_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        139,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"block_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        block_bl,
                        c"block_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        140,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"block_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        block_bl,
                        c"mid_stack".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        141,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"mid_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 3. `middle`'s ScopeInfo is `block_scope_info->OuterScopeInfo()`.
        // Its blocklist covers [middle, grandOuter) -> `mid_stack` and `mid_local`.
        let mid_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(block_scope_info.arrow().arrow().arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_mid_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            mid_scope_info,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string_set_heap_object(maybe_mid_bl.base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        149,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_mid_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mid_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_mid_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        mid_bl,
                        c"mid_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        151,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"mid_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        mid_bl,
                        c"mid_local".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        152,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"mid_local\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        mid_bl,
                        c"mid_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        153,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"mid_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        mid_bl,
                        c"go_stack".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        154,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(mid_bl, \"go_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 4. `grandOuter`'s ScopeInfo is `mid_scope_info->OuterScopeInfo()`.
        // Its blocklist covers [grandOuter, script) -> `go_stack` and `go_local`.
        let go_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(mid_scope_info.arrow().arrow().arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_go_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            go_scope_info,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string_set_heap_object(maybe_go_bl.base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        162,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_go_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let go_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_go_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        go_bl,
                        c"go_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        164,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(go_bl, \"go_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        go_bl,
                        c"go_local".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        165,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(go_bl, \"go_local\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        go_bl,
                        c"go_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        166,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(go_bl, \"go_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_splits_block_lists_across_multiple_context_boundaries_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SplitsBlockListsAcrossMultipleContextBoundaries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 103)).0, get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 103), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 103), UniquePtrDebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest>, UniquePtrDebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest>(TestFactoryImpl::<DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest>::new_debug_block_list_test_splits_block_lists_across_multiple_context_boundaries_test())).0) as *mut TestFactoryBase)
    };
}

impl DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest),
    pub delete: unsafe fn(*mut DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest),
    pub set_up: unsafe fn(*mut DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest),
    pub test_body: unsafe fn(*mut DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest),
    pub setup: unsafe fn(
        *mut DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTestVtable {
        destroy: DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest::destroy,
        delete: |p0| unsafe {
            DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function outer(outer_ctx) {\n      let outer_stack = 1;\n      function middleNoContext(mid_stack) {\n        let mid_local = 2;\n        {\n          let block_stack = 3;\n          return function inner(in_stack) {\n            return outer_ctx + in_stack;\n          };\n        }\n      }\n      return middleNoContext(10);\n    }\n    var inner_fn = outer(42);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let inner_blocklist =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        // Neither `block` nor `middleNoContext` allocates a context, so `inner`'s
        // blocklist [inner, outer) accumulates stack variables from `inner`,
        // `block`, and `middleNoContext`.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"in_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        195,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"in_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"block_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        196,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"block_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"mid_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        197,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"mid_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"mid_local".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        198,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"mid_local\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"outer_stack".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        199,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"outer_stack\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(inner_blocklist),
                        c"outer_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        200,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(inner_blocklist, \"outer_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // `outer`'s blocklist [outer, script) contains `outer_stack`.
        let outer_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(SharedFunctionInfo::scope_info(inner_sfi.arrow().arrow().arrow()).arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_outer_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            outer_scope_info,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string_set_heap_object(maybe_outer_bl.base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        207,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_outer_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let outer_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_outer_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"outer_stack".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        209,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"outer_stack\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        outer_bl,
                        c"outer_ctx".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        210,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(outer_bl, \"outer_ctx\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_accumulates_through_non_context_allocating_scopes_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AccumulatesThroughNonContextAllocatingScopes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 169)).0, get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 169), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 169), UniquePtrDebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest>, UniquePtrDebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest>(TestFactoryImpl::<DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest>::new_debug_block_list_test_accumulates_through_non_context_allocating_scopes_test())).0) as *mut TestFactoryBase)
    };
}

impl DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest),
    pub delete: unsafe fn(*mut DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest),
    pub set_up: unsafe fn(*mut DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest),
    pub test_body: unsafe fn(*mut DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest),
    pub setup: unsafe fn(
        *mut DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTestVtable {
        destroy: DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest::destroy,
        delete: |p0| unsafe {
            DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestCachesResultOnSubsequentCallsTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestCachesResultOnSubsequentCallsTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function outer(a) {\n      let b = 1;\n      return function inner() { return a; };\n    }\n    var inner_fn = outer(1);\n  ".as_ptr());
        let inner_sfi =
            DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"inner_fn".as_ptr());
        let first =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        let second =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), inner_sfi);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<StringSet>, Tagged<StringSet>>(
                &raw mut gtest_ar,
                c"*first".as_ptr(),
                c"*second".as_ptr(),
                &first.deref(),
                &second.deref(),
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
                        c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_caches_result_on_subsequent_calls_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CachesResultOnSubsequentCalls".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                213,
            ))
            .0,
            get_type_id_debug_block_list_test(),
            SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrDebugBlockListTestCachesResultOnSubsequentCallsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DebugBlockListTestCachesResultOnSubsequentCallsTest>,
                    UniquePtrDebugBlockListTestCachesResultOnSubsequentCallsTest,
                >(TestFactoryImpl::<
                    DebugBlockListTestCachesResultOnSubsequentCallsTest,
                >::new_debug_block_list_test_caches_result_on_subsequent_calls_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DebugBlockListTestCachesResultOnSubsequentCallsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestCachesResultOnSubsequentCallsTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTestCachesResultOnSubsequentCallsTest),
    pub delete: unsafe fn(*mut DebugBlockListTestCachesResultOnSubsequentCallsTest),
    pub set_up: unsafe fn(*mut DebugBlockListTestCachesResultOnSubsequentCallsTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTestCachesResultOnSubsequentCallsTest),
    pub test_body: unsafe fn(*mut DebugBlockListTestCachesResultOnSubsequentCallsTest),
    pub setup:
        unsafe fn(*mut DebugBlockListTestCachesResultOnSubsequentCallsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTestCachesResultOnSubsequentCallsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTestCachesResultOnSubsequentCallsTestVtable {
        destroy: DebugBlockListTestCachesResultOnSubsequentCallsTest::destroy,
        delete: |p0| unsafe {
            DebugBlockListTestCachesResultOnSubsequentCallsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugBlockListTestCachesResultOnSubsequentCallsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function f() {\n      let a = 42;\n      let b = 21;\n      () => b;\n      {\n        const c = 'foo';\n      }\n      return function g() {};\n    }\n    var g_fn = f();\n  ".as_ptr());
        let g_sfi = DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"g_fn".as_ptr());
        let g_bl =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), g_sfi);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(g_bl),
                        c"a".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        245,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(g_bl),
                        c"b".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        246,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(g_bl),
                        c"c".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        247,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let f_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(SharedFunctionInfo::scope_info(g_sfi.arrow().arrow().arrow()).arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_f_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            f_scope_info,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string_set_heap_object(maybe_f_bl.base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        253,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_f_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let f_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_f_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        f_bl,
                        c"a".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        255,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"a\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        f_bl,
                        c"b".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        256,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        f_bl,
                        c"c".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        257,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_sibling_inner_block_not_included_in_block_lists_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SiblingInnerBlockNotIncludedInBlockLists".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 229)).0, get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 229), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 229), UniquePtrDebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest>, UniquePtrDebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest>(TestFactoryImpl::<DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest>::new_debug_block_list_test_sibling_inner_block_not_included_in_block_lists_test())).0) as *mut TestFactoryBase)
    };
}

impl DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTestVtable {
    pub destroy: unsafe fn(*mut DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest),
    pub delete: unsafe fn(*mut DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest),
    pub set_up: unsafe fn(*mut DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest),
    pub tear_down: unsafe fn(*mut DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest),
    pub test_body: unsafe fn(*mut DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest),
    pub setup: unsafe fn(
        *mut DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTestVtable {
        destroy: DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest::destroy,
        delete: |p0| unsafe {
            DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest {
    pub base: DebugBlockListTest,
}

impl DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"\n    function f() {\n      let a = 42;\n      let b = 21;\n      () => b;\n      {\n        const c = 'foo';\n        return function g() {};\n      }\n    }\n    var g_fn = f();\n  ".as_ptr());
        let g_sfi = DebugBlockListTest::get_shared_function_info(this as *mut DebugBlockListTest, c"g_fn".as_ptr());
        let g_bl =
            ensure_locals_block_list(TestWithNativeContext::isolate(this as *const TestWithNativeContext), g_sfi);
        // `g`'s blocklist [g, f) contains `c` from the enclosing inner block,
        // but not `a` or `b` from `f`.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(g_bl),
                        c"c".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        281,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"c\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(g_bl),
                        c"a".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        282,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(g_bl),
                        c"b".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        283,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(g_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // `f`'s blocklist [f, script) contains `a`, and must NOT contain `c` from
        // the inner block.
        let f_scope_info = DirectHandle::<ScopeInfo>::with_object(
            ScopeInfo::outer_scope_info_2(SharedFunctionInfo::scope_info(g_sfi.arrow().arrow().arrow()).arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let maybe_f_bl = Isolate::locals_block_list_cache_get(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            f_scope_info,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_string_set_heap_object(maybe_f_bl.base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        291,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsStringSet(maybe_f_bl)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let f_bl = DirectHandle::<StringSet>::with_object(
            cast::<TaggedUnion<Union<TheHole, StringSet>>, Tagged<StringSet>, StringSet, Union<TheHole, StringSet>>(
                maybe_f_bl,
            ),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        f_bl,
                        c"a".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        293,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"a\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        f_bl,
                        c"b".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        294,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        f_bl,
                        c"c".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        295,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(f_bl, \"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Verify `calculate_scope_block_list` on the inner block scope directly.
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                g_sfi.arrow().arrow().arrow(),
            )),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let debug_scope_info = ensure_debug_script_scope_info(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            script,
        );
        let mut g_scope = find_closure_scope_i32(
            DirectHandle::<DebugScriptScopeInfo>::from_handle(debug_scope_info),
            SharedFunctionInfo::start_position(g_sfi.arrow().arrow().arrow()),
            SharedFunctionInfo::end_position(g_sfi.arrow().arrow().arrow()),
            ScopeType::FUNCTION_SCOPE,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                        DebugScriptScope,
                        OptionalDestructBaseTrue<DebugScriptScope>,
                    >::has_value_2(
                        &raw const g_scope.base.base.base.base.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        304,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_scope.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut inner_block_scope = DebugScriptScope::parent(optional::<DebugScriptScope>::arrow_mut(&raw mut g_scope));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(__optional_storage_base::<
                        DebugScriptScope,
                        OptionalDestructBaseTrue<DebugScriptScope>,
                    >::has_value_2(
                        &raw const inner_block_scope.base.base.base.base.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        306,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_block_scope.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugScriptScope::needs_context(optional::<
                        DebugScriptScope,
                    >::arrow_mut(
                        &raw mut inner_block_scope
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        307,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inner_block_scope->needs_context()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let block_bl = calculate_scope_block_list(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            *optional::<DebugScriptScope>::deref_mut_2(&raw mut inner_block_scope),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(block_bl),
                        c"c".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        311,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"c\")".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(block_bl),
                        c"a".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        312,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugBlockListTest::has_in_block_list(
                        this as *mut DebugBlockListTest,
                        DirectHandle::<StringSet>::from_handle(block_bl),
                        c"b".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/debug/debug-block-list-unittest.cc"),
                        313,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HasInBlockList(block_bl, \"b\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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

pub static DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_enclosing_inner_block_separated_from_outer_function_and_calculate_scope_block_list_test_test_info()
 {
    *DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DebugBlockListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 262)).0, get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 262), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".as_ptr(), 262), UniquePtrDebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest>, UniquePtrDebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest>(TestFactoryImpl::<DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest>::new_debug_block_list_test_enclosing_inner_block_separated_from_outer_function_and_calculate_scope_block_list_test())).0) as *mut TestFactoryBase)
    };
}

impl DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DebugBlockListTest::construct(this as *mut DebugBlockListTest);
        *(this as *mut *const rt::Table) = rt::table!(DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugBlockListTest::destroy(this as *mut DebugBlockListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTestVtable {
    pub destroy:
        unsafe fn(*mut DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest),
    pub delete:
        unsafe fn(*mut DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest),
    pub set_up:
        unsafe fn(*mut DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest),
    pub tear_down:
        unsafe fn(*mut DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest),
    pub test_body:
        unsafe fn(*mut DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest),
    pub setup: unsafe fn(
        *mut DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_VTABLE: rt::Const<(rt::VTable<DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTestVtable { destroy: DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest::destroy, delete: |p0| unsafe {
        DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));
