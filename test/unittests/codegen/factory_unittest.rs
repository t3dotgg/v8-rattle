// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/factory-unittest.cc

use std::ptr;
use crate::include::v8_internal::MB;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest,
    UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest,
    UniquePtrFactoryCodeBuilderTestFactoryCodeBuilderTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::{AllocationSpace, AllocationType, MAXIMAL_CODE_RANGE_SIZE, PLATFORM_REQUIRES_CODE_RANGE};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_factory_code_builder_oom_test, get_type_id_test_with_isolate_with_internal_isolate_mixin,
};
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderTestFactoryCodeBuilderTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(FactoryCodeBuilderTestFactoryCodeBuilderTest, base: InternalTestWithIsolate);

impl FactoryCodeBuilderTestFactoryCodeBuilderTest {
    pub unsafe fn test_body(&self) {
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = TestWithIsolate::i_isolate(self)
            .heap_mut()
            .max_regular_heap_object_size(AllocationType::Code)
            .wrapping_add(1);
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(rt::array_size::<u8>(instruction_size as usize, 0)).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = Ptr::null();
        desc.unwinding_info_size = 0;
        desc.origin = Ptr::null();
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        check!(
            TestWithIsolate::i_isolate(self)
                .heap_mut()
                .in_space(code.instruction_stream().base, AllocationSpace::CODE_LO_SPACE),
            c"i_isolate()->heap()->InSpace(code->instruction_stream(), CODE_LO_SPACE)"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FactoryCodeBuilderTest".p(), rt::zeroed!(allocator<i8>))).0), c"Factory_CodeBuilder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/codegen/factory-unittest.cc".p(), 20), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/factory-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFactoryCodeBuilderTestFactoryCodeBuilderTest>(TestFactoryImpl::<FactoryCodeBuilderTestFactoryCodeBuilderTest>::new_factory_code_builder_test_factory_code_builder_test())).0).release().cast())
    };
}

impl FactoryCodeBuilderTestFactoryCodeBuilderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FACTORY_CODE_BUILDER_TEST_FACTORY_CODE_BUILDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: FactoryCodeBuilderTestFactoryCodeBuilderTestVtable {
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

/// This needs to be large enough to create a new nosnap Isolate, but smaller
/// than MAXIMAL_CODE_RANGE_SIZE so we can recover from the OOM.
pub const INSTRUCTION_SIZE: i32 = 100 * MB;

const _: () = assert!((INSTRUCTION_SIZE as usize) < MAXIMAL_CODE_RANGE_SIZE || !PLATFORM_REQUIRES_CODE_RANGE);

pub unsafe fn near_heap_limit_callback_plain(p0: *mut rt::c_void, p1: usize, p2: usize) -> usize {
    near_heap_limit_callback(Ptr::new(p0), p1, p2)
}

pub unsafe fn near_heap_limit_callback(
    raw_bool: Ptr<rt::c_void>,
    current_heap_limit: usize,
    initial_heap_limit: usize,
) -> usize {
    let oom_triggered = raw_bool.cast::<bool>();
    *oom_triggered.m() = true;
    (INSTRUCTION_SIZE * 2) as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest {
    pub base: InternalTestWithIsolate,
    pub oom_triggered: bool,
}

rt::derives!(FactoryCodeBuilderOOMTest, base: InternalTestWithIsolate);

impl FactoryCodeBuilderOOMTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FACTORY_CODE_BUILDER_OOM_TEST_VTABLE));
        self.m().oom_triggered = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        V8_FLAGS.max_old_space_size.set((INSTRUCTION_SIZE / MB / 2) as usize); // In MB.
        // Keep semi-space size small so that the heuristics don't think we have
        // enough combined space for the allocation.
        V8_FLAGS.max_semi_space_size.set(8);
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        self.isolate()
            .heap_mut()
            .add_near_heap_limit_callback(Some(near_heap_limit_callback_plain), self.oom_triggered.p().cast());
    }

    #[inline]
    pub unsafe fn oom_triggered(&self) -> bool { self.oom_triggered }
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
        type_info: ptr::null(),
        slots: FactoryCodeBuilderOOMTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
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
pub struct FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest {
    pub base: FactoryCodeBuilderOOMTest,
}

rt::derives!(FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest, base: FactoryCodeBuilderOOMTest);

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(INSTRUCTION_SIZE as usize * size_of::<u8>()).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.instr_size = INSTRUCTION_SIZE;
        desc.buffer = instructions.get();
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        check!(!code.is_null(), c"!code.is_null()");
        check!(self.oom_triggered(), c"oom_triggered()");
    }
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_factory_code_builder_oom_test_factory_code_builder_build_oom_test_test_info() {
    *FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FactoryCodeBuilderOOMTest".p(), rt::zeroed!(allocator<i8>))).0), c"Factory_CodeBuilder_BuildOOM".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_factory_code_builder_oom_test(), SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_set_up_case_or_suite_factory_code_builder_oom_test(c"../../test/unittests/codegen/factory-unittest.cc".p(), 78), SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/factory-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest>(TestFactoryImpl::<FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest>::new_factory_code_builder_oom_test_factory_code_builder_build_oom_test())).0).release().cast())
    };
}

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FactoryCodeBuilderOOMTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_BUILD_OOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FactoryCodeBuilderOOMTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FactoryCodeBuilderOOMTestFactoryCodeBuilderBuildOOMTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FactoryCodeBuilderOOMTest).set_up() },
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
pub struct FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest {
    pub base: FactoryCodeBuilderOOMTest,
}

rt::derives!(FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest, base: FactoryCodeBuilderOOMTest);

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(INSTRUCTION_SIZE as usize * size_of::<u8>()).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.instr_size = INSTRUCTION_SIZE;
        desc.buffer = instructions.get();
        let code: MaybeDirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), desc.p(), CodeKind::FOR_TESTING));
            MaybeDirectHandle::from_maybe_handle(t.try_build())
        };
        check!(code.is_null(), c"code.is_null()");
        check!(!self.oom_triggered(), c"!oom_triggered()");
    }
}

pub static FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_factory_code_builder_oom_test_factory_code_builder_try_build_oom_test_test_info() {
    *FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FactoryCodeBuilderOOMTest".p(), rt::zeroed!(allocator<i8>))).0), c"Factory_CodeBuilder_TryBuildOOM".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_type_id_factory_code_builder_oom_test(), SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_set_up_case_or_suite_factory_code_builder_oom_test(c"../../test/unittests/codegen/factory-unittest.cc".p(), 91), SuiteApiResolver::<FactoryCodeBuilderOOMTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/factory-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest>(TestFactoryImpl::<FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest>::new_factory_code_builder_oom_test_factory_code_builder_try_build_oom_test())).0).release().cast())
    };
}

impl FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FactoryCodeBuilderOOMTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FACTORY_CODE_BUILDER_OOM_TEST_FACTORY_CODE_BUILDER_TRY_BUILD_OOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FactoryCodeBuilderOOMTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: FactoryCodeBuilderOOMTestFactoryCodeBuilderTryBuildOOMTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut FactoryCodeBuilderOOMTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
