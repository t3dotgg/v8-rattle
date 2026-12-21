// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-536271629-unittest.cc

use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String;
use crate::lib::memory::{
    UniquePtrSloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest,
    UniquePtrSloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_lt};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::scope_info::ScopeInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn get_function(
    context: Local<Context>,
    global: Local<Object>,
    name: Local<String>,
) -> DirectHandle<JSFunction> {
    cast::<JSFunction, objects::Object, _, _>(Utils::open_direct_handle_data(
        Ptr::to(&mut global.get(context, Local::from_local(name))).to_local_checked().deref().cast(),
    ))
}

/// A SharedFunctionInfo whose ScopeInfo says that the parameters are not simple
/// must never end up on the mapped arguments path: the arguments object would be
/// allocated with the strict arguments map and then be given the larger fast
/// aliased arguments map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest {
    pub base: TestWithContext,
}

rt::derives!(SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest, base: TestWithContext);

impl SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"function nonSimple(a, b = 0) { var g = () => a; return arguments[0]; }function duplicate(a, a) { var g = () => a; return arguments[0]; }nonSimple(1, 2);duplicate(1, 2);".p());
        let global = self.context().global();
        let non_simple = get_function(self.context(), global, TestWithIsolate::new_string(self, c"nonSimple".p()));
        let duplicate = get_function(self.context(), global, TestWithIsolate::new_string(self, c"duplicate".p()));
        let non_simple_scope_info =
            <DirectHandle<ScopeInfo>>::with_object(non_simple.shared().scope_info(), TestWithIsolate::i_isolate(self));
        check!(!non_simple_scope_info.has_simple_parameters(), c"!non_simple_scope_info->HasSimpleParameters()");
        check!(
            duplicate.shared().scope_info().has_simple_parameters(),
            c"duplicate->shared()->scope_info()->HasSimpleParameters()"
        );
        check!(duplicate.shared().has_duplicate_parameters(), c"duplicate->shared()->has_duplicate_parameters()");
        // Emulate the incompatible ScopeInfo that a mismatched code cache can install
        // on an otherwise simple-parameter function.
        duplicate.shared().set_scope_info(non_simple_scope_info.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        expect_death_if_supported!(
            TestWithIsolate::run_js(self, c"duplicate(1, 2)".p()),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"RunJS(\"duplicate(1, 2)\")",
            c"../../test/unittests/regress/regress-536271629-unittest.cc",
            58
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SloppyArgumentsScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"MappedArgumentsWithNonSimpleScopeInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regress/regress-536271629-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-536271629-unittest.cc".p(), 33), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-536271629-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest>(TestFactoryImpl::<SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest>::new_sloppy_arguments_scope_info_test_mapped_arguments_with_non_simple_scope_info_test())).0).release().cast())
    };
}

impl SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_MAPPED_ARGUMENTS_WITH_NON_SIMPLE_SCOPE_INFO_TEST_VTABLE
        ));
        // A SharedFunctionInfo whose ScopeInfo says that the parameters are not simple
        // must never end up on the mapped arguments path: the arguments object would be
        // allocated with the strict arguments map and then be given the larger fast
        // aliased arguments map.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SloppyArgumentsScopeInfoTestMappedArgumentsWithNonSimpleScopeInfoTestVtable {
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

/// The mapped arguments path allocates with the sloppy arguments map and then
/// installs the fast aliased arguments map, so the two must have the same
/// instance size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest {
    pub base: TestWithContext,
}

rt::derives!(SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest, base: TestWithContext);

impl SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let context = TestWithIsolate::i_isolate(self).raw_native_context();
        let sloppy_size = context.sloppy_arguments_map().instance_size();
        check_eq!(
            sloppy_size,
            context.fast_aliased_arguments_map().instance_size(),
            c"sloppy_size == context->fast_aliased_arguments_map()->instance_size()"
        );
        check_eq!(
            sloppy_size,
            context.slow_aliased_arguments_map().instance_size(),
            c"sloppy_size == context->slow_aliased_arguments_map()->instance_size()"
        );
        check_lt!(
            context.strict_arguments_map().instance_size(),
            sloppy_size,
            c"context->strict_arguments_map()->instance_size() < sloppy_size"
        );
    }
}

pub static SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sloppy_arguments_scope_info_test_arguments_map_instance_sizes_test_test_info() {
    *SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SloppyArgumentsScopeInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArgumentsMapInstanceSizes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regress/regress-536271629-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-536271629-unittest.cc".p(), 64), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-536271629-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest>(TestFactoryImpl::<SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest>::new_sloppy_arguments_scope_info_test_arguments_map_instance_sizes_test())).0).release().cast())
    };
}

impl SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SLOPPY_ARGUMENTS_SCOPE_INFO_TEST_ARGUMENTS_MAP_INSTANCE_SIZES_TEST_VTABLE));
        // The mapped arguments path allocates with the sloppy arguments map and then
        // installs the fast aliased arguments map, so the two must have the same
        // instance size.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SloppyArgumentsScopeInfoTestArgumentsMapInstanceSizesTestVtable {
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
