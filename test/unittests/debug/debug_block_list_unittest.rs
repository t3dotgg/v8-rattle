// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-block-list-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrDebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest,
    UniquePtrDebugBlockListTestCachesResultOnSubsequentCallsTest,
    UniquePtrDebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest,
    UniquePtrDebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest,
    UniquePtrDebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest,
    UniquePtrDebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest,
    UniquePtrDebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::common::globals::ScopeType;
use crate::src::debug::debug_block_list::{calculate_scope_block_list, ensure_locals_block_list};
use crate::src::debug::debug_scope_info::{ensure_debug_script_scope_info, find_closure_scope_i32};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::{Object, is_string_set_heap_object};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_debug_block_list_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_2, expect_eq_3, expect_false, expect_false_2,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBlockListTest {
    pub base: TestWithNativeContext,
}

rt::derives!(DebugBlockListTest, base: TestWithNativeContext);

impl DebugBlockListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEBUG_BLOCK_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn get_shared_function_info(&self, name: Ptr<i8>) -> DirectHandle<SharedFunctionInfo> {
        let val = DirectHandle::<Object, Handle<Object>>::from_handle(self.run_js(name));
        let func = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(val);
        direct_handle_tagged(func.shared(), self.isolate())
    }

    #[inline]
    pub unsafe fn has_in_block_list(&self, blocklist: DirectHandle<StringSet>, name: Ptr<i8>) -> bool {
        let str_ = <DirectHandle<String>>::from_handle(
            self.isolate().factory().internalize_utf8_string(string_view::from_value(name)),
        );
        blocklist.has(self.isolate(), str_)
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
        type_info: ptr::null(),
        slots: DebugBlockListTestVtable {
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
pub struct DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest, base: DebugBlockListTest);

impl DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function f(a) {\n      let local = 1;\n      return a + local;\n    }\n    function empty() {}\n    var arrow = () => {};\n  ".p());
        let sfi = self.get_shared_function_info(c"f".p());
        let blocklist = ensure_locals_block_list(self.isolate(), sfi);
        expect_eq_3!(
            Ptr::to(&mut blocklist.number_of_elements()),
            Ptr::to(&mut 3),
            c"blocklist->NumberOfElements()",
            c"3u",
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            49
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(blocklist), c"a".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(blocklist, \"a\")",
            50
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(blocklist), c"local".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(blocklist, \"local\")",
            51
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(blocklist), c"this".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(blocklist, \"this\")",
            52
        );
        let empty_sfi = self.get_shared_function_info(c"empty".p());
        let empty_bl = ensure_locals_block_list(self.isolate(), empty_sfi);
        expect_eq_3!(
            Ptr::to(&mut empty_bl.number_of_elements()),
            Ptr::to(&mut 1),
            c"empty_bl->NumberOfElements()",
            c"1u",
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            56
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(empty_bl), c"this".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(empty_bl, \"this\")",
            57
        );
        let arrow_sfi = self.get_shared_function_info(c"arrow".p());
        let arrow_bl = ensure_locals_block_list(self.isolate(), arrow_sfi);
        expect_eq_3!(
            Ptr::to(&mut arrow_bl.number_of_elements()),
            Ptr::to(&mut 0),
            c"arrow_bl->NumberOfElements()",
            c"0u",
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            61
        );
        expect_false_2!(
            self.has_in_block_list(DirectHandle::from_handle(arrow_bl), c"this".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(arrow_bl, \"this\")",
            62
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"TopLevelFunctionCollectsOwnStackLocals".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 37), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest>(TestFactoryImpl::<DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest>::new_debug_block_list_test_top_level_function_collects_own_stack_locals_test())).0).release().cast())
    };
}

impl DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_BLOCK_LIST_TEST_TOP_LEVEL_FUNCTION_COLLECTS_OWN_STACK_LOCALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DebugBlockListTestTopLevelFunctionCollectsOwnStackLocalsTestVtable {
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
pub struct DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest, base: DebugBlockListTest);

impl DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function outer(param_stack, param_ctx) {\n      let stack_let = 1;\n      var stack_var = 2;\n      let ctx_let = 3;\n      return function inner(inner_stack) {\n        return param_ctx + ctx_let + inner_stack;\n      };\n    }\n    var inner_fn = outer(10, 20);\n  ".p());
        let inner_sfi = self.get_shared_function_info(c"inner_fn".p());
        let inner_bl = ensure_locals_block_list(self.isolate(), inner_sfi);
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(inner_bl), c"inner_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_bl, \"inner_stack\")",
            81
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(inner_bl), c"param_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_bl, \"param_stack\")",
            82
        );
        let outer_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(inner_sfi.scope_info().outer_scope_info_2(), self.isolate());
        let maybe_outer_bl = self.isolate().locals_block_list_cache_get(outer_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_outer_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_outer_bl)",
            88
        );
        let outer_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_outer_bl),
            self.isolate(),
        );
        // Stack-allocated outer variables and parameters must be in outer's
        // blocklist.
        expect_true!(
            self.has_in_block_list(outer_bl, c"param_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"param_stack\")",
            93
        );
        expect_true!(
            self.has_in_block_list(outer_bl, c"stack_let".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"stack_let\")",
            94
        );
        expect_true!(
            self.has_in_block_list(outer_bl, c"stack_var".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"stack_var\")",
            95
        );
        // Context-allocated outer variables and parameters must not be in the
        // blocklist.
        expect_false!(
            self.has_in_block_list(outer_bl, c"param_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"param_ctx\")",
            99
        );
        expect_false_2!(
            self.has_in_block_list(outer_bl, c"ctx_let".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"ctx_let\")",
            100
        );
    }
}

pub static DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_collects_stack_allocated_locals_and_parameters_from_outer_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectsStackAllocatedLocalsAndParametersFromOuter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 65)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 65), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 65), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest>(TestFactoryImpl::<DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest>::new_debug_block_list_test_collects_stack_allocated_locals_and_parameters_from_outer_test())).0).release().cast())
    };
}

impl DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_BLOCK_LIST_TEST_COLLECTS_STACK_ALLOCATED_LOCALS_AND_PARAMETERS_FROM_OUTER_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DebugBlockListTestCollectsStackAllocatedLocalsAndParametersFromOuterTestVtable {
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
pub struct DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest, base: DebugBlockListTest);

impl DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function grandOuter(go_stack, go_ctx) {\n      let go_local = 1;\n      return function middle(mid_stack, mid_ctx) {\n        let mid_local = 2;\n        {\n          let block_stack = 3;\n          let block_ctx = 4;\n          return function inner(in_stack) {\n            return go_ctx + mid_ctx + block_ctx + in_stack;\n          };\n        }\n      };\n    }\n    var inner_fn = grandOuter(1, 2)(3, 4);\n  ".p());
        let inner_sfi = self.get_shared_function_info(c"inner_fn".p());
        let inner_blocklist = ensure_locals_block_list(self.isolate(), inner_sfi);
        // 1. `inner`'s blocklist covers [inner, block) -> `in_stack`.
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"in_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"in_stack\")",
            127
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"block_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"block_stack\")",
            128
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"block_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"block_ctx\")",
            129
        );
        // 2. `block`'s ScopeInfo is `inner->scope_info()->OuterScopeInfo()`.
        // Its blocklist covers [block, middle) -> `block_stack`.
        let block_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(inner_sfi.scope_info().outer_scope_info_2(), self.isolate());
        let maybe_block_bl = self.isolate().locals_block_list_cache_get(block_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_block_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_block_bl)",
            137
        );
        let block_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_block_bl),
            self.isolate(),
        );
        expect_true!(
            self.has_in_block_list(block_bl, c"block_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(block_bl, \"block_stack\")",
            139
        );
        expect_false!(
            self.has_in_block_list(block_bl, c"block_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(block_bl, \"block_ctx\")",
            140
        );
        expect_false!(
            self.has_in_block_list(block_bl, c"mid_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(block_bl, \"mid_stack\")",
            141
        );
        // 3. `middle`'s ScopeInfo is `block_scope_info->OuterScopeInfo()`.
        // Its blocklist covers [middle, grandOuter) -> `mid_stack` and `mid_local`.
        let mid_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(block_scope_info.outer_scope_info_2(), self.isolate());
        let maybe_mid_bl = self.isolate().locals_block_list_cache_get(mid_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_mid_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_mid_bl)",
            149
        );
        let mid_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_mid_bl),
            self.isolate(),
        );
        expect_true!(
            self.has_in_block_list(mid_bl, c"mid_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(mid_bl, \"mid_stack\")",
            151
        );
        expect_true!(
            self.has_in_block_list(mid_bl, c"mid_local".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(mid_bl, \"mid_local\")",
            152
        );
        expect_false!(
            self.has_in_block_list(mid_bl, c"mid_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(mid_bl, \"mid_ctx\")",
            153
        );
        expect_false!(
            self.has_in_block_list(mid_bl, c"go_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(mid_bl, \"go_stack\")",
            154
        );
        // 4. `grandOuter`'s ScopeInfo is `mid_scope_info->OuterScopeInfo()`.
        // Its blocklist covers [grandOuter, script) -> `go_stack` and `go_local`.
        let go_scope_info = <DirectHandle<ScopeInfo>>::with_object(mid_scope_info.outer_scope_info_2(), self.isolate());
        let maybe_go_bl = self.isolate().locals_block_list_cache_get(go_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_go_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_go_bl)",
            162
        );
        let go_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_go_bl),
            self.isolate(),
        );
        expect_true!(
            self.has_in_block_list(go_bl, c"go_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(go_bl, \"go_stack\")",
            164
        );
        expect_true!(
            self.has_in_block_list(go_bl, c"go_local".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(go_bl, \"go_local\")",
            165
        );
        expect_false_2!(
            self.has_in_block_list(go_bl, c"go_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(go_bl, \"go_ctx\")",
            166
        );
    }
}

pub static DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_splits_block_lists_across_multiple_context_boundaries_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitsBlockListsAcrossMultipleContextBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 103), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest>(TestFactoryImpl::<DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest>::new_debug_block_list_test_splits_block_lists_across_multiple_context_boundaries_test())).0).release().cast())
    };
}

impl DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEBUG_BLOCK_LIST_TEST_SPLITS_BLOCK_LISTS_ACROSS_MULTIPLE_CONTEXT_BOUNDARIES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DebugBlockListTestSplitsBlockListsAcrossMultipleContextBoundariesTestVtable {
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
pub struct DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest, base: DebugBlockListTest);

impl DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function outer(outer_ctx) {\n      let outer_stack = 1;\n      function middleNoContext(mid_stack) {\n        let mid_local = 2;\n        {\n          let block_stack = 3;\n          return function inner(in_stack) {\n            return outer_ctx + in_stack;\n          };\n        }\n      }\n      return middleNoContext(10);\n    }\n    var inner_fn = outer(42);\n  ".p());
        let inner_sfi = self.get_shared_function_info(c"inner_fn".p());
        let inner_blocklist = ensure_locals_block_list(self.isolate(), inner_sfi);
        // Neither `block` nor `middleNoContext` allocates a context, so `inner`'s
        // blocklist [inner, outer) accumulates stack variables from `inner`,
        // `block`, and `middleNoContext`.
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"in_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"in_stack\")",
            195
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"block_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"block_stack\")",
            196
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"mid_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"mid_stack\")",
            197
        );
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"mid_local".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"mid_local\")",
            198
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"outer_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"outer_stack\")",
            199
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(inner_blocklist), c"outer_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(inner_blocklist, \"outer_ctx\")",
            200
        );
        // `outer`'s blocklist [outer, script) contains `outer_stack`.
        let outer_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(inner_sfi.scope_info().outer_scope_info_2(), self.isolate());
        let maybe_outer_bl = self.isolate().locals_block_list_cache_get(outer_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_outer_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_outer_bl)",
            207
        );
        let outer_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_outer_bl),
            self.isolate(),
        );
        expect_true!(
            self.has_in_block_list(outer_bl, c"outer_stack".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"outer_stack\")",
            209
        );
        expect_false_2!(
            self.has_in_block_list(outer_bl, c"outer_ctx".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(outer_bl, \"outer_ctx\")",
            210
        );
    }
}

pub static DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_accumulates_through_non_context_allocating_scopes_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccumulatesThroughNonContextAllocatingScopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 169), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest>(TestFactoryImpl::<DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest>::new_debug_block_list_test_accumulates_through_non_context_allocating_scopes_test())).0).release().cast())
    };
}

impl DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_BLOCK_LIST_TEST_ACCUMULATES_THROUGH_NON_CONTEXT_ALLOCATING_SCOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DebugBlockListTestAccumulatesThroughNonContextAllocatingScopesTestVtable {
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
pub struct DebugBlockListTestCachesResultOnSubsequentCallsTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestCachesResultOnSubsequentCallsTest, base: DebugBlockListTest);

impl DebugBlockListTestCachesResultOnSubsequentCallsTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function outer(a) {\n      let b = 1;\n      return function inner() { return a; };\n    }\n    var inner_fn = outer(1);\n  ".p());
        let inner_sfi = self.get_shared_function_info(c"inner_fn".p());
        let first = ensure_locals_block_list(self.isolate(), inner_sfi);
        let second = ensure_locals_block_list(self.isolate(), inner_sfi);
        expect_eq_2!(
            Ptr::to(&mut first.deref()),
            Ptr::to(&mut second.deref()),
            Tagged<StringSet>,
            Tagged<StringSet>,
            c"*first",
            c"*second",
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            226
        );
    }
}

pub static DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_caches_result_on_subsequent_calls_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"CachesResultOnSubsequentCalls".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 213)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 213), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 213), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestCachesResultOnSubsequentCallsTest>(TestFactoryImpl::<DebugBlockListTestCachesResultOnSubsequentCallsTest>::new_debug_block_list_test_caches_result_on_subsequent_calls_test())).0).release().cast())
    };
}

impl DebugBlockListTestCachesResultOnSubsequentCallsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_BLOCK_LIST_TEST_CACHES_RESULT_ON_SUBSEQUENT_CALLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DebugBlockListTestCachesResultOnSubsequentCallsTestVtable {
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
pub struct DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest, base: DebugBlockListTest);

impl DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function f() {\n      let a = 42;\n      let b = 21;\n      () => b;\n      {\n        const c = 'foo';\n      }\n      return function g() {};\n    }\n    var g_fn = f();\n  ".p());
        let g_sfi = self.get_shared_function_info(c"g_fn".p());
        let g_bl = ensure_locals_block_list(self.isolate(), g_sfi);
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(g_bl), c"a".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(g_bl, \"a\")",
            245
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(g_bl), c"b".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(g_bl, \"b\")",
            246
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(g_bl), c"c".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(g_bl, \"c\")",
            247
        );
        let f_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(g_sfi.scope_info().outer_scope_info_2(), self.isolate());
        let maybe_f_bl = self.isolate().locals_block_list_cache_get(f_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_f_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_f_bl)",
            253
        );
        let f_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_f_bl),
            self.isolate(),
        );
        expect_true!(
            self.has_in_block_list(f_bl, c"a".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(f_bl, \"a\")",
            255
        );
        expect_false!(
            self.has_in_block_list(f_bl, c"b".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(f_bl, \"b\")",
            256
        );
        expect_false_2!(
            self.has_in_block_list(f_bl, c"c".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(f_bl, \"c\")",
            257
        );
    }
}

pub static DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_sibling_inner_block_not_included_in_block_lists_test_test_info() {
    *DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"SiblingInnerBlockNotIncludedInBlockLists".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 229), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest>(TestFactoryImpl::<DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest>::new_debug_block_list_test_sibling_inner_block_not_included_in_block_lists_test())).0).release().cast())
    };
}

impl DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_BLOCK_LIST_TEST_SIBLING_INNER_BLOCK_NOT_INCLUDED_IN_BLOCK_LISTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DebugBlockListTestSiblingInnerBlockNotIncludedInBlockListsTestVtable {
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
pub struct DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest {
    pub base: DebugBlockListTest,
}

rt::derives!(DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest, base: DebugBlockListTest);

impl DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest {
    pub unsafe fn test_body(&self) {
        self.run_js(c"\n    function f() {\n      let a = 42;\n      let b = 21;\n      () => b;\n      {\n        const c = 'foo';\n        return function g() {};\n      }\n    }\n    var g_fn = f();\n  ".p());
        let g_sfi = self.get_shared_function_info(c"g_fn".p());
        let g_bl = ensure_locals_block_list(self.isolate(), g_sfi);
        // `g`'s blocklist [g, f) contains `c` from the enclosing inner block,
        // but not `a` or `b` from `f`.
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(g_bl), c"c".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(g_bl, \"c\")",
            281
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(g_bl), c"a".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(g_bl, \"a\")",
            282
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(g_bl), c"b".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(g_bl, \"b\")",
            283
        );
        // `f`'s blocklist [f, script) contains `a`, and must NOT contain `c` from
        // the inner block.
        let f_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(g_sfi.scope_info().outer_scope_info_2(), self.isolate());
        let maybe_f_bl = self.isolate().locals_block_list_cache_get(f_scope_info);
        assert_true!(
            is_string_set_heap_object(maybe_f_bl.base),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"IsStringSet(maybe_f_bl)",
            291
        );
        let f_bl = <DirectHandle<StringSet>>::with_object(
            cast::<StringSet, Union<TheHole, StringSet>, _, Tagged<StringSet>>(maybe_f_bl),
            self.isolate(),
        );
        expect_true!(
            self.has_in_block_list(f_bl, c"a".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(f_bl, \"a\")",
            293
        );
        expect_false!(
            self.has_in_block_list(f_bl, c"b".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(f_bl, \"b\")",
            294
        );
        expect_false!(
            self.has_in_block_list(f_bl, c"c".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(f_bl, \"c\")",
            295
        );
        // Verify `calculate_scope_block_list` on the inner block scope directly.
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(g_sfi.script()),
            self.isolate(),
        );
        let debug_scope_info = ensure_debug_script_scope_info(self.isolate(), script);
        let g_scope = find_closure_scope_i32(
            DirectHandle::from_handle(debug_scope_info),
            g_sfi.start_position(),
            g_sfi.end_position(),
            ScopeType::FUNCTION_SCOPE,
        );
        assert_true!(
            g_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"g_scope.has_value()",
            304
        );
        let inner_block_scope = g_scope.arrow_mut_2().parent();
        assert_true!(
            inner_block_scope.base.has_value_2(),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"inner_block_scope.has_value()",
            306
        );
        expect_false!(
            inner_block_scope.arrow_mut_2().needs_context(),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"inner_block_scope->needs_context()",
            307
        );
        let block_bl = calculate_scope_block_list(self.isolate(), *inner_block_scope.deref_mut());
        expect_true!(
            self.has_in_block_list(DirectHandle::from_handle(block_bl), c"c".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(block_bl, \"c\")",
            311
        );
        expect_false!(
            self.has_in_block_list(DirectHandle::from_handle(block_bl), c"a".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(block_bl, \"a\")",
            312
        );
        expect_false_2!(
            self.has_in_block_list(DirectHandle::from_handle(block_bl), c"b".p()),
            c"../../test/unittests/debug/debug-block-list-unittest.cc",
            c"HasInBlockList(block_bl, \"b\")",
            313
        );
    }
}

pub static DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_block_list_test_enclosing_inner_block_separated_from_outer_function_and_calculate_scope_block_list_test_test_info()
 {
    *DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugBlockListTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockList".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 262)).0), get_type_id_debug_block_list_test(), SuiteApiResolver::<DebugBlockListTest>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 262), SuiteApiResolver::<DebugBlockListTest>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-block-list-unittest.cc".p(), 262), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest>(TestFactoryImpl::<DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest>::new_debug_block_list_test_enclosing_inner_block_separated_from_outer_function_and_calculate_scope_block_list_test())).0).release().cast())
    };
}

impl DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DebugBlockListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEBUG_BLOCK_LIST_TEST_ENCLOSING_INNER_BLOCK_SEPARATED_FROM_OUTER_FUNCTION_AND_CALCULATE_SCOPE_BLOCK_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DebugBlockListTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: DebugBlockListTestEnclosingInnerBlockSeparatedFromOuterFunctionAndCalculateScopeBlockListTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));
