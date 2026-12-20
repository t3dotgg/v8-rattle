// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/basic-block-profiler-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0e5b, unique_ptr_417f};
use crate::lib::list::list_d9b3;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::diagnostics::basic_block_profiler::{BasicBlockProfiler, BasicBlockProfilerData};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTester {
    pub base: RawMachineAssemblerTester_i32,
    pub flag_scope_: FlagScope<bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTester_vtable {
    pub destroy: unsafe fn(*mut BasicBlockProfilerTester),
    pub delete: unsafe fn(*mut BasicBlockProfilerTester),
    pub Generate: unsafe fn(*mut BasicBlockProfilerTester) -> usize,
}

impl rt::Destroy for BasicBlockProfilerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicBlockProfilerTester) { BasicBlockProfilerTester::dtor(this) }
}

pub static BasicBlockProfilerTester_VTABLE: rt::Const<(rt::VTable<BasicBlockProfilerTester_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicBlockProfilerTester_vtable {
            destroy: BasicBlockProfilerTester::dtor,
            delete: |p0| unsafe {
                BasicBlockProfilerTester::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| unsafe { RawMachineAssemblerTester_i32::Generate(p0 as *mut RawMachineAssemblerTester_i32) },
        },
    },));

impl BasicBlockProfilerTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BasicBlockProfilerTester_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).flag_scope_);
        RawMachineAssemblerTester_i32::dtor(this as *mut RawMachineAssemblerTester_i32);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTester_i32::ctor_MachineType(
            this as *mut RawMachineAssemblerTester_i32,
            isolate,
            zone,
            MachineType::Int32(),
        );
        (*this).base.base_CallHelper_i32.vptr =
            &raw const BasicBlockProfilerTester_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).flag_scope_,
            &raw mut (*v8_flags.p()).turbo_profiling,
            true,
        );
    }

    #[inline]
    pub unsafe fn ResetCounts(this: *mut Self) {
        BasicBlockProfiler::ResetCounts(
            BasicBlockProfiler::Get(),
            RawMachineAssembler::isolate(&raw const (*this).base.base_RawMachineAssembler),
        );
    }

    #[inline]
    pub unsafe fn Expect(this: *mut Self, size: usize, expected: *mut u32) {
        let l = BasicBlockProfiler::data_list(BasicBlockProfiler::Get());
        let _cmp = CmpNEImpl_i32_i32(0, list_d9b3::size(l) as i32);
        rt::check!(_cmp, V8_Fatal, c"0 != static_cast<int>(l->size())");
        let data = (*list_d9b3::back_const(l)).get() as *const BasicBlockProfilerData;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(size as i32, BasicBlockProfilerData::n_blocks(data) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(size) == static_cast<int>(data->n_blocks())");
        let counts = BasicBlockProfilerData::counts(data);
        for i in 0..size {
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(*expected.add(i), *counts.add(i));
            rt::check!(_cmp, V8_Fatal, c"expected[i] == counts[i]");
        }
    }

    #[inline]
    pub unsafe fn SetCounts(this: *mut Self, size: usize, new_counts: *mut u32) {
        let l = BasicBlockProfiler::data_list(BasicBlockProfiler::Get());
        let _cmp = CmpNEImpl_i32_i32(0, list_d9b3::size(l) as i32);
        rt::check!(_cmp, V8_Fatal, c"0 != static_cast<int>(l->size())");
        let data = (*list_d9b3::back_const(l)).get();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(size as i32, BasicBlockProfilerData::n_blocks(data) as i32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(size) == static_cast<int>(data->n_blocks())");
        let counts = BasicBlockProfilerData::counts(data) as *mut u32;
        for i in 0..size {
            *counts.add(i) = *new_counts.add(i);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTest_ProfileDiamond_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTest_ProfileDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut BasicBlockProfilerTest_ProfileDiamond_Test),
    pub delete: unsafe fn(*mut BasicBlockProfilerTest_ProfileDiamond_Test),
    pub SetUp: unsafe fn(*mut BasicBlockProfilerTest_ProfileDiamond_Test),
    pub TearDown: unsafe fn(*mut BasicBlockProfilerTest_ProfileDiamond_Test),
    pub TestBody: unsafe fn(*mut BasicBlockProfilerTest_ProfileDiamond_Test),
    pub Setup: unsafe fn(*mut BasicBlockProfilerTest_ProfileDiamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicBlockProfilerTest_ProfileDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<BasicBlockProfilerTest_ProfileDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockProfilerTest_ProfileDiamond_Test_vtable {
        destroy: BasicBlockProfilerTest_ProfileDiamond_Test::dtor,
        delete: |p0| unsafe {
            BasicBlockProfilerTest_ProfileDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicBlockProfilerTest_ProfileDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicBlockProfilerTest_ProfileDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BasicBlockProfilerTest_ProfileDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, BasicBlockProfilerTester);
        BasicBlockProfilerTester::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut blocka = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blocka = rt::guard(&raw mut blocka);
        let mut blockb = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _blockb = rt::guard(&raw mut blockb);
        let mut end = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        RawMachineAssembler::Branch(
            &raw mut (*m).base.base_RawMachineAssembler,
            RawMachineAssembler::Parameter(&raw mut (*m).base.base_RawMachineAssembler, 0),
            &raw mut blocka,
            &raw mut blockb,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base.base_RawMachineAssembler, &raw mut blocka);
        RawMachineAssembler::Goto(&raw mut (*m).base.base_RawMachineAssembler, &raw mut end);
        RawMachineAssembler::Bind(&raw mut (*m).base.base_RawMachineAssembler, &raw mut blockb);
        RawMachineAssembler::Goto(&raw mut (*m).base.base_RawMachineAssembler, &raw mut end);
        RawMachineAssembler::Bind(&raw mut (*m).base.base_RawMachineAssembler, &raw mut end);
        RawMachineAssembler::Return(
            &raw mut (*m).base.base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 0),
        );
        RawMachineAssemblerTester_i32::GenerateCode(m as *mut RawMachineAssemblerTester_i32);
        {
            let mut expected: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
            BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
        }
        CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, 0);
        {
            let mut expected: [u32; 7] = [1, 1, 1, 0, 0, 1, 0];
            BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
        }
        BasicBlockProfilerTester::ResetCounts(m);
        CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, 1);
        {
            let mut expected: [u32; 7] = [1, 0, 0, 1, 1, 1, 0];
            BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
        }
        CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, 0);
        {
            let mut expected: [u32; 7] = [2, 1, 1, 1, 1, 2, 0];
            BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
        }
        // Set the counters very high, to verify that they saturate rather than
        // overflowing.
        let mut near_overflow: [u32; 7] =
            [u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, 0];
        BasicBlockProfilerTester::SetCounts(m, rt::len(&raw const near_overflow), &raw mut near_overflow as *mut u32);
        BasicBlockProfilerTester::Expect(m, rt::len(&raw const near_overflow), &raw mut near_overflow as *mut u32);
        CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, 0);
        CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, 0);
        let mut expected: [u32; 7] = [u32::MAX, u32::MAX, u32::MAX, u32::MAX - 1, u32::MAX - 1, u32::MAX, 0];
        BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
    }
}

pub static BasicBlockProfilerTest_ProfileDiamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicBlockProfilerTest_ProfileDiamond_Test_test_info_() {
    *BasicBlockProfilerTest_ProfileDiamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicBlockProfilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProfileDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_0e5b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicBlockProfilerTest_ProfileDiamond_Test>>(
                    TestFactoryImpl::<BasicBlockProfilerTest_ProfileDiamond_Test>::internal_new_e3451(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockProfilerTest_ProfileDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTest_ProfileLoop_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTest_ProfileLoop_Test_vtable {
    pub destroy: unsafe fn(*mut BasicBlockProfilerTest_ProfileLoop_Test),
    pub delete: unsafe fn(*mut BasicBlockProfilerTest_ProfileLoop_Test),
    pub SetUp: unsafe fn(*mut BasicBlockProfilerTest_ProfileLoop_Test),
    pub TearDown: unsafe fn(*mut BasicBlockProfilerTest_ProfileLoop_Test),
    pub TestBody: unsafe fn(*mut BasicBlockProfilerTest_ProfileLoop_Test),
    pub Setup: unsafe fn(*mut BasicBlockProfilerTest_ProfileLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicBlockProfilerTest_ProfileLoop_Test_VTABLE: rt::Const<(
    rt::VTable<BasicBlockProfilerTest_ProfileLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockProfilerTest_ProfileLoop_Test_vtable {
        destroy: BasicBlockProfilerTest_ProfileLoop_Test::dtor,
        delete: |p0| unsafe {
            BasicBlockProfilerTest_ProfileLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicBlockProfilerTest_ProfileLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicBlockProfilerTest_ProfileLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BasicBlockProfilerTest_ProfileLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, BasicBlockProfilerTester);
        BasicBlockProfilerTester::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let mut header = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _header = rt::guard(&raw mut header);
        let mut body = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _body = rt::guard(&raw mut body);
        let mut end = RawMachineLabel::new(RawMachineLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        let one = RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 1);
        RawMachineAssembler::Goto(&raw mut (*m).base.base_RawMachineAssembler, &raw mut header);
        RawMachineAssembler::Bind(&raw mut (*m).base.base_RawMachineAssembler, &raw mut header);
        let count = RawMachineAssembler::Phi_Node_ptr(
            &raw mut (*m).base.base_RawMachineAssembler,
            machine_representation::kWord32,
            RawMachineAssembler::Parameter(&raw mut (*m).base.base_RawMachineAssembler, 0),
            one,
        );
        RawMachineAssembler::Branch(
            &raw mut (*m).base.base_RawMachineAssembler,
            count,
            &raw mut body,
            &raw mut end,
            branch_hint::kNone,
        );
        RawMachineAssembler::Bind(&raw mut (*m).base.base_RawMachineAssembler, &raw mut body);
        Node::ReplaceInput(
            count,
            1,
            RawMachineAssembler::Int32Sub(&raw mut (*m).base.base_RawMachineAssembler, count, one),
        );
        RawMachineAssembler::Goto(&raw mut (*m).base.base_RawMachineAssembler, &raw mut header);
        RawMachineAssembler::Bind(&raw mut (*m).base.base_RawMachineAssembler, &raw mut end);
        RawMachineAssembler::Return(&raw mut (*m).base.base_RawMachineAssembler, one);
        RawMachineAssemblerTester_i32::GenerateCode(m as *mut RawMachineAssemblerTester_i32);
        {
            let mut expected: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
            BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
        }
        let mut runs: [u32; 4] = [0, 1, 500, 10000];
        let mut i: usize = 0;
        while i < rt::len(&raw const runs) {
            {
                BasicBlockProfilerTester::ResetCounts(m);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    1,
                    CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, *(&raw mut runs as *mut u32).add(i) as i32),
                );
                rt::check!(_cmp, V8_Fatal, c"1 == m.Call(static_cast<int>(runs[i]))");
                let mut expected: [u32; 7] = [
                    1,
                    (*(&raw mut runs as *mut u32).add(i)).wrapping_add(1),
                    *(&raw mut runs as *mut u32).add(i),
                    *(&raw mut runs as *mut u32).add(i),
                    1,
                    1,
                    0,
                ];
                BasicBlockProfilerTester::Expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static BasicBlockProfilerTest_ProfileLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicBlockProfilerTest_ProfileLoop_Test_test_info_() {
    *BasicBlockProfilerTest_ProfileLoop_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_417f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"BasicBlockProfilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ProfileLoop".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        117,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                    117,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                    117,
                ),
                unique_ptr_417f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicBlockProfilerTest_ProfileLoop_Test>>(
                        TestFactoryImpl::<BasicBlockProfilerTest_ProfileLoop_Test>::internal_new_022fb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BasicBlockProfilerTest_ProfileLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
