// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/factory-unittest.cc

use crate::include::v8_internal::MB;
use crate::lib::memory::{
    UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest,
    UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest,
    UniquePtrFactoryCodeBuilderTestFactoryCodeBuilderTest, UniquePtrU8ArrayU8, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::check;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationSpace, AllocationType, MAXIMAL_CODE_RANGE_SIZE, PLATFORM_REQUIRES_CODE_RANGE};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::Heap;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_factory_code_builder_oom_test, get_type_id_test_with_isolate_with_internal_isolate_mixin,
};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderTestFactoryCodeBuilderTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl FactoryCodeBuilderTestFactoryCodeBuilderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = Heap::max_regular_heap_object_size(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            AllocationType::Code,
        )
        .wrapping_add(1);
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(rt::array_size::<u8>(
                instruction_size as usize,
                0
            )) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        check!(
            Heap::in_space(
                Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                Code::instruction_stream(code.arrow().arrow().arrow()).base,
                AllocationSpace::CODE_LO_SPACE
            ),
            c"i_isolate()->heap()->InSpace(code->instruction_stream(), CODE_LO_SPACE)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFactoryCodeBuilderTestFactoryCodeBuilderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FactoryCodeBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Factory_CodeBuilder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrFactoryCodeBuilderTestFactoryCodeBuilderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FactoryCodeBuilderTestFactoryCodeBuilderTest>>(TestFactoryImplVtable::<FactoryCodeBuilderTestFactoryCodeBuilderTest>::new_factory_code_builder_test_factory_code_builder_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FactoryCodeBuilderTestFactoryCodeBuilderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const FACTORY_CODE_BUILDER_TEST_FACTORY_CODE_BUILDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderTestFactoryCodeBuilderTestVtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderTestFactoryCodeBuilderTest),
    pub delete: unsafe fn(*mut FactoryCodeBuilderTestFactoryCodeBuilderTest),
    pub set_up: unsafe fn(*mut FactoryCodeBuilderTestFactoryCodeBuilderTest),
    pub tear_down: unsafe fn(*mut FactoryCodeBuilderTestFactoryCodeBuilderTest),
    pub test_body: unsafe fn(*mut FactoryCodeBuilderTestFactoryCodeBuilderTest),
    pub setup: unsafe fn(*mut FactoryCodeBuilderTestFactoryCodeBuilderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FACTORY_CODE_BUILDER_TEST_FACTORY_CODE_BUILDER_TEST_VTABLE: rt::Const<(
    rt::VTable<FactoryCodeBuilderTestFactoryCodeBuilderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryCodeBuilderTestFactoryCodeBuilderTestVtable {
        destroy: FactoryCodeBuilderTestFactoryCodeBuilderTest::destroy,
        delete: |p0| unsafe {
            FactoryCodeBuilderTestFactoryCodeBuilderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FactoryCodeBuilderTestFactoryCodeBuilderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This needs to be large enough to create a new nosnap Isolate, but smaller
/// than MAXIMAL_CODE_RANGE_SIZE so we can recover from the OOM.
pub const INSTRUCTION_SIZE: i32 = 100 * MB;

const _: () = assert!((INSTRUCTION_SIZE as usize) < MAXIMAL_CODE_RANGE_SIZE || !PLATFORM_REQUIRES_CODE_RANGE);

pub unsafe fn near_heap_limit_callback(
    raw_bool: *mut rt::c_void,
    current_heap_limit: usize,
    initial_heap_limit: usize,
) -> usize {
    let oom_triggered = raw_bool as *mut bool;
    *oom_triggered = true;
    (INSTRUCTION_SIZE * 2) as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub oom_triggered: bool,
}

impl FactoryCodeBuilderOOMTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const FACTORY_CODE_BUILDER_OOM_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).oom_triggered = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_old_space_size, (INSTRUCTION_SIZE / MB / 2) as usize); // In MB.
        // Keep semi-space size small so that the heuristics don't think we have
        // enough combined space for the allocation.
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_semi_space_size, 8);
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        Heap::add_near_heap_limit_callback(
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            Some(near_heap_limit_callback),
            &raw mut (*this).oom_triggered as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn oom_triggered(this: *const Self) -> bool { (*this).oom_triggered }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTestVtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub delete: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub set_up: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub tear_down: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub test_body: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub setup: unsafe fn(*mut FactoryCodeBuilderOOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_VTABLE: rt::Const<(rt::VTable<FactoryCodeBuilderOOMTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FactoryCodeBuilderOOMTestVtable {
            destroy: FactoryCodeBuilderOOMTest::destroy,
            delete: |p0| unsafe {
                FactoryCodeBuilderOOMTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: FactoryCodeBuilderOOMTest::set_up,
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest {
    pub base: FactoryCodeBuilderOOMTest,
}

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(size_of::<[u8; 104857600]>()) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.instr_size = INSTRUCTION_SIZE;
        desc.buffer = instructions.get();
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        check!(!code.is_null(), c"!code.is_null()");
        check!(FactoryCodeBuilderOOMTest::oom_triggered(this as *const FactoryCodeBuilderOOMTest), c"oom_triggered()");
    }
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_factory_code_builder_oom_test_factory_code_builder_build_oom_test_test_info() {
    *FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FactoryCodeBuilderOOMTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Factory_CodeBuilder_BuildOOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_factory_code_builder_oom_test(),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_set_up_case_or_suite_factory_code_builder_oom_test(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest>>(TestFactoryImplVtable::<FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest>::new_factory_code_builder_oom_test_factory_code_builder_build_oom_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FactoryCodeBuilderOOMTest::construct(this as *mut FactoryCodeBuilderOOMTest);
        *(this as *mut *const rt::Table) =
            &raw const FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FactoryCodeBuilderOOMTest::destroy(this as *mut FactoryCodeBuilderOOMTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTestVtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest),
    pub delete: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest),
    pub set_up: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest),
    pub tear_down: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest),
    pub test_body: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest),
    pub setup:
        unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_VTABLE: rt::Const<(
    rt::VTable<FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTestVtable {
        destroy: FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest::destroy,
        delete: |p0| unsafe {
            FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FactoryCodeBuilderOOMTest::set_up(p0 as *mut FactoryCodeBuilderOOMTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest {
    pub base: FactoryCodeBuilderOOMTest,
}

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(size_of::<[u8; 104857600]>()) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.instr_size = INSTRUCTION_SIZE;
        desc.buffer = instructions.get();
        let code: MaybeDirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const desc, CodeKind::FOR_TESTING));
            MaybeDirectHandle::<Code>::from_maybe_handle(CodeBuilder::try_build(t))
        };
        check!(code.is_null(), c"code.is_null()");
        check!(
            !FactoryCodeBuilderOOMTest::oom_triggered(this as *const FactoryCodeBuilderOOMTest),
            c"!oom_triggered()"
        );
    }
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_factory_code_builder_oom_test_factory_code_builder_try_build_oom_test_test_info() {
    *FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FactoryCodeBuilderOOMTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Factory_CodeBuilder_TryBuildOOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_type_id_factory_code_builder_oom_test(),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_set_up_case_or_suite_factory_code_builder_oom_test(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest>,
                >(TestFactoryImplVtable::<
                    FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest,
                >::new_factory_code_builder_oom_test_factory_code_builder_try_build_oom_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FactoryCodeBuilderOOMTest::construct(this as *mut FactoryCodeBuilderOOMTest);
        *(this as *mut *const rt::Table) =
            &raw const FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FactoryCodeBuilderOOMTest::destroy(this as *mut FactoryCodeBuilderOOMTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTestVtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest),
    pub delete: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest),
    pub set_up: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest),
    pub tear_down: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest),
    pub test_body: unsafe fn(*mut FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest),
    pub setup: unsafe fn(
        *mut FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_VTABLE: rt::Const<(
    rt::VTable<FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTestVtable {
        destroy: FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest::destroy,
        delete: |p0| unsafe {
            FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { FactoryCodeBuilderOOMTest::set_up(p0 as *mut FactoryCodeBuilderOOMTest) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
