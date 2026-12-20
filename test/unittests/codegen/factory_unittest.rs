// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/factory-unittest.cc

use crate::include::v8_internal::MB;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0895, unique_ptr_9176, unique_ptr_a3b1, unique_ptr_u8_array,
};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{CODE_LO_SPACE, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::heap::heap::Heap;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_FactoryCodeBuilderOOMTest, internal_GetTypeId_TestWithIsolate_417_06a64,
};
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderTest_Factory_CodeBuilder_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderTest_Factory_CodeBuilder_Test_vtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderTest_Factory_CodeBuilder_Test),
    pub delete: unsafe fn(*mut FactoryCodeBuilderTest_Factory_CodeBuilder_Test),
    pub SetUp: unsafe fn(*mut FactoryCodeBuilderTest_Factory_CodeBuilder_Test),
    pub TearDown: unsafe fn(*mut FactoryCodeBuilderTest_Factory_CodeBuilder_Test),
    pub TestBody: unsafe fn(*mut FactoryCodeBuilderTest_Factory_CodeBuilder_Test),
    pub Setup:
        unsafe fn(*mut FactoryCodeBuilderTest_Factory_CodeBuilder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FactoryCodeBuilderTest_Factory_CodeBuilder_Test_VTABLE: rt::Const<(
    rt::VTable<FactoryCodeBuilderTest_Factory_CodeBuilder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryCodeBuilderTest_Factory_CodeBuilder_Test_vtable {
        destroy: FactoryCodeBuilderTest_Factory_CodeBuilder_Test::dtor,
        delete: |p0| unsafe {
            FactoryCodeBuilderTest_Factory_CodeBuilder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FactoryCodeBuilderTest_Factory_CodeBuilder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FactoryCodeBuilderTest_Factory_CodeBuilder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const FactoryCodeBuilderTest_Factory_CodeBuilder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = Heap::MaxRegularHeapObjectSize(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            allocation_type::kCode,
        )
        .wrapping_add(1);
        let mut instructions = unique_ptr_u8_array::new_445(rt::operator_new(rt::array_size::<u8>(
            instruction_size as usize,
            0,
        )) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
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
            rt::local!(t_2, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(
                t_2,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const desc,
                code_kind::FOR_TESTING,
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_2))
        };
        rt::check!(
            Heap::InSpace(
                Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                Code::instruction_stream(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                CODE_LO_SPACE
            ),
            V8_Fatal,
            c"i_isolate()->heap()->InSpace(code->instruction_stream(), CODE_LO_SPACE)"
        );
    }
}

pub static FactoryCodeBuilderTest_Factory_CodeBuilder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FactoryCodeBuilderTest_Factory_CodeBuilder_Test_test_info_() {
    *FactoryCodeBuilderTest_Factory_CodeBuilder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9176);
        string::ctor_0(t_1.p(), c"FactoryCodeBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Factory_CodeBuilder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_9176::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FactoryCodeBuilderTest_Factory_CodeBuilder_Test>>(
                    TestFactoryImpl::<FactoryCodeBuilderTest_Factory_CodeBuilder_Test>::internal_new_93267(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FactoryCodeBuilderTest_Factory_CodeBuilder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// This needs to be large enough to create a new nosnap Isolate, but smaller
/// than kMaximalCodeRangeSize so we can recover from the OOM.
pub const kInstructionSize: i32 = 100 * MB;

pub unsafe fn NearHeapLimitCallback(
    raw_bool: *mut rt::c_void,
    current_heap_limit: usize,
    initial_heap_limit: usize,
) -> usize {
    let oom_triggered = raw_bool as *mut bool;
    *oom_triggered = true;
    (kInstructionSize * 2) as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
    pub oom_triggered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest_vtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub delete: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub SetUp: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub TearDown: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub TestBody: unsafe fn(*mut FactoryCodeBuilderOOMTest),
    pub Setup: unsafe fn(*mut FactoryCodeBuilderOOMTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FactoryCodeBuilderOOMTest_VTABLE: rt::Const<(rt::VTable<FactoryCodeBuilderOOMTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FactoryCodeBuilderOOMTest_vtable {
            destroy: FactoryCodeBuilderOOMTest::dtor,
            delete: |p0| unsafe {
                FactoryCodeBuilderOOMTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: FactoryCodeBuilderOOMTest::SetUp,
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FactoryCodeBuilderOOMTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const FactoryCodeBuilderOOMTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).oom_triggered_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        FlagValue::<usize>::Set_usize(
            &raw mut (*v8_flags.p()).max_old_space_size,
            (kInstructionSize / MB / 2) as usize,
        ); // In MB.
        // Keep semi-space size small so that the heuristics don't think we have
        // enough combined space for the allocation.
        FlagValue::<usize>::Set_usize(&raw mut (*v8_flags.p()).max_semi_space_size, 8);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        Heap::AddNearHeapLimitCallback(
            Isolate::heap(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            Some(NearHeapLimitCallback),
            &raw mut (*this).oom_triggered_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn oom_triggered(this: *const Self) -> bool { (*this).oom_triggered_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test {
    pub base: FactoryCodeBuilderOOMTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_vtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test),
    pub delete: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test),
    pub SetUp: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test),
    pub TearDown: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test),
    pub TestBody: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test),
    pub Setup: unsafe fn(
        *mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_VTABLE: rt::Const<(
    rt::VTable<FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_vtable {
        destroy: FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test::dtor,
        delete: |p0| unsafe {
            FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FactoryCodeBuilderOOMTest::SetUp(p0 as *mut FactoryCodeBuilderOOMTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FactoryCodeBuilderOOMTest::ctor(this as *mut FactoryCodeBuilderOOMTest);
        *(this as *mut *const rt::Table) =
            &raw const FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut instructions = unique_ptr_u8_array::new_445(rt::operator_new(size_of::<[u8; 104857600]>()) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
        let mut desc = CodeDesc::new();
        desc.instr_size = kInstructionSize;
        desc.buffer = instructions.get();
        let code: DirectHandle<Code> = {
            rt::local!(t_2, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(
                t_2,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const desc,
                code_kind::FOR_TESTING,
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_2))
        };
        rt::check!(!code.is_null(), V8_Fatal, c"!code.is_null()");
        rt::check!(
            FactoryCodeBuilderOOMTest::oom_triggered(this as *const FactoryCodeBuilderOOMTest),
            V8_Fatal,
            c"oom_triggered()"
        );
    }
}

pub static FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_test_info_() {
    *FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0895);
        string::ctor_0(t_1.p(), c"FactoryCodeBuilderOOMTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Factory_CodeBuilder_BuildOOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FactoryCodeBuilderOOMTest(),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_fe21e(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_0895::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test>,
                >(TestFactoryImpl::<
                    FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test,
                >::internal_new_f70db());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FactoryCodeBuilderOOMTest_Factory_CodeBuilder_BuildOOM_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FactoryCodeBuilderOOMTest::dtor(this as *mut FactoryCodeBuilderOOMTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test {
    pub base: FactoryCodeBuilderOOMTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_vtable {
    pub destroy: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test),
    pub delete: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test),
    pub SetUp: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test),
    pub TearDown: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test),
    pub TestBody: unsafe fn(*mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test),
    pub Setup: unsafe fn(
        *mut FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_VTABLE: rt::Const<(
    rt::VTable<FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_vtable {
        destroy: FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test::dtor,
        delete: |p0| unsafe {
            FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { FactoryCodeBuilderOOMTest::SetUp(p0 as *mut FactoryCodeBuilderOOMTest) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FactoryCodeBuilderOOMTest::ctor(this as *mut FactoryCodeBuilderOOMTest);
        *(this as *mut *const rt::Table) =
            &raw const FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut instructions = unique_ptr_u8_array::new_445(rt::operator_new(size_of::<[u8; 104857600]>()) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
        let mut desc = CodeDesc::new();
        desc.instr_size = kInstructionSize;
        desc.buffer = instructions.get();
        let code: MaybeDirectHandle<Code> = {
            rt::local!(t_2, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(
                t_2,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const desc,
                code_kind::FOR_TESTING,
            );
            MaybeDirectHandle::<Code>::internal_new_T_271_1b3f5(Factory_CodeBuilder::TryBuild(t_2))
        };
        rt::check!(code.is_null(), V8_Fatal, c"code.is_null()");
        rt::check!(
            !FactoryCodeBuilderOOMTest::oom_triggered(this as *const FactoryCodeBuilderOOMTest),
            V8_Fatal,
            c"!oom_triggered()"
        );
    }
}

pub static FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_test_info_() {
    *FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3b1);
        string::ctor_0(t_1.p(), c"FactoryCodeBuilderOOMTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Factory_CodeBuilder_TryBuildOOM".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FactoryCodeBuilderOOMTest(),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_fe21e(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<FactoryCodeBuilderOOMTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/factory-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_a3b1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test>,
                >(TestFactoryImpl::<
                    FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test,
                >::internal_new_76836());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FactoryCodeBuilderOOMTest_Factory_CodeBuilder_TryBuildOOM_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FactoryCodeBuilderOOMTest::dtor(this as *mut FactoryCodeBuilderOOMTest); }
}
