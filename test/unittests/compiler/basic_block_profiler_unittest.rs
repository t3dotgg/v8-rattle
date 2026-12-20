// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/basic-block-profiler-unittest.cc

use crate::lib::list::ListBasicBlockProfilerData;
use crate::lib::memory::{
    UniquePtrBasicBlockProfilerTestProfileDiamondTest, UniquePtrBasicBlockProfilerTestProfileLoopTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq, check_eq_2, check_ne};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel, RawMachineLabelType};
use crate::src::diagnostics::basic_block_profiler::{BasicBlockProfiler, BasicBlockProfilerData};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTesterVtable;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTester {
    pub base: RawMachineAssemblerTesterVtable<i32>,
    pub flag_scope: FlagScope<bool>,
}

impl BasicBlockProfilerTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_call_helper.vptr =
            &raw const BASIC_BLOCK_PROFILER_TESTER_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::destroy(&raw mut (*this).flag_scope);
        RawMachineAssemblerTesterVtable::<i32>::destroy(this as *mut RawMachineAssemblerTesterVtable<i32>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        RawMachineAssemblerTesterVtable::<i32>::construct_machine_type_i32(
            this as *mut RawMachineAssemblerTesterVtable<i32>,
            isolate,
            zone,
            MachineType::Int32(),
        );
        (*this).base.base_call_helper.vptr =
            &raw const BASIC_BLOCK_PROFILER_TESTER_VTABLE.0.0.slots as *const rt::Table;
        FlagScope::<bool>::construct(&raw mut (*this).flag_scope, &raw mut (*V8_FLAGS.p()).turbo_profiling, true);
    }

    #[inline]
    pub unsafe fn reset_counts(this: *mut Self) {
        BasicBlockProfiler::reset_counts(
            BasicBlockProfiler::get(),
            RawMachineAssembler::isolate(&raw const (*this).base.base_raw_machine_assembler),
        );
    }

    #[inline]
    pub unsafe fn expect(this: *mut Self, size: usize, expected: *mut u32) {
        let l = BasicBlockProfiler::data_list(BasicBlockProfiler::get());
        check_ne!(0, ListBasicBlockProfilerData::size(l) as i32, c"0 != static_cast<int>(l->size())");
        let data = (*ListBasicBlockProfilerData::back_const(l)).get() as *const BasicBlockProfilerData;
        check_eq!(
            size as i32,
            BasicBlockProfilerData::n_blocks(data) as i32,
            c"static_cast<int>(size) == static_cast<int>(data->n_blocks())"
        );
        let counts = BasicBlockProfilerData::counts(data);
        for i in 0..size {
            check_eq_2!(*expected.add(i), *counts.add(i), c"expected[i] == counts[i]");
        }
    }

    #[inline]
    pub unsafe fn set_counts(this: *mut Self, size: usize, new_counts: *mut u32) {
        let l = BasicBlockProfiler::data_list(BasicBlockProfiler::get());
        check_ne!(0, ListBasicBlockProfilerData::size(l) as i32, c"0 != static_cast<int>(l->size())");
        let data = (*ListBasicBlockProfilerData::back_const(l)).get();
        check_eq!(
            size as i32,
            BasicBlockProfilerData::n_blocks(data) as i32,
            c"static_cast<int>(size) == static_cast<int>(data->n_blocks())"
        );
        let counts = BasicBlockProfilerData::counts(data) as *mut u32;
        for i in 0..size {
            *counts.add(i) = *new_counts.add(i);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTesterVtable {
    pub destroy: unsafe fn(*mut BasicBlockProfilerTester),
    pub delete: unsafe fn(*mut BasicBlockProfilerTester),
    pub generate: unsafe fn(*mut BasicBlockProfilerTester) -> usize,
}

impl rt::Destroy for BasicBlockProfilerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicBlockProfilerTester) { BasicBlockProfilerTester::destroy(this) }
}

pub static BASIC_BLOCK_PROFILER_TESTER_VTABLE: rt::Const<(rt::VTable<BasicBlockProfilerTesterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicBlockProfilerTesterVtable {
            destroy: BasicBlockProfilerTester::destroy,
            delete: |p0| unsafe {
                BasicBlockProfilerTester::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| unsafe {
                RawMachineAssemblerTesterVtable::<i32>::generate(p0 as *mut RawMachineAssemblerTesterVtable<i32>)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTestProfileDiamondTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BasicBlockProfilerTestProfileDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = BasicBlockProfilerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, end = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        RawMachineAssembler::branch(
            &raw mut (*m).base.base_raw_machine_assembler,
            RawMachineAssembler::parameter(&raw mut (*m).base.base_raw_machine_assembler, 0),
            &raw mut blocka,
            &raw mut blockb,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base.base_raw_machine_assembler, &raw mut blocka);
        RawMachineAssembler::goto(&raw mut (*m).base.base_raw_machine_assembler, &raw mut end);
        RawMachineAssembler::bind(&raw mut (*m).base.base_raw_machine_assembler, &raw mut blockb);
        RawMachineAssembler::goto(&raw mut (*m).base.base_raw_machine_assembler, &raw mut end);
        RawMachineAssembler::bind(&raw mut (*m).base.base_raw_machine_assembler, &raw mut end);
        RawMachineAssembler::return_(
            &raw mut (*m).base.base_raw_machine_assembler,
            RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 0),
        );
        RawMachineAssemblerTesterVtable::<i32>::generate_code(m as *mut RawMachineAssemblerTesterVtable<i32>);
        {
            let mut expected: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
            BasicBlockProfilerTester::expect(m, arraysize!(expected), &raw mut expected as *mut u32);
        }
        CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, 0);
        {
            let mut expected: [u32; 7] = [1, 1, 1, 0, 0, 1, 0];
            BasicBlockProfilerTester::expect(m, arraysize!(expected), &raw mut expected as *mut u32);
        }
        BasicBlockProfilerTester::reset_counts(m);
        CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, 1);
        {
            let mut expected: [u32; 7] = [1, 0, 0, 1, 1, 1, 0];
            BasicBlockProfilerTester::expect(m, arraysize!(expected), &raw mut expected as *mut u32);
        }
        CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, 0);
        {
            let mut expected: [u32; 7] = [2, 1, 1, 1, 1, 2, 0];
            BasicBlockProfilerTester::expect(m, arraysize!(expected), &raw mut expected as *mut u32);
        }
        // Set the counters very high, to verify that they saturate rather than
        // overflowing.
        let mut near_overflow: [u32; 7] =
            [u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, 0];
        BasicBlockProfilerTester::set_counts(m, arraysize!(near_overflow), &raw mut near_overflow as *mut u32);
        BasicBlockProfilerTester::expect(m, arraysize!(near_overflow), &raw mut near_overflow as *mut u32);
        CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, 0);
        CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, 0);
        let mut expected: [u32; 7] = [u32::MAX, u32::MAX, u32::MAX, u32::MAX - 1, u32::MAX - 1, u32::MAX, 0];
        BasicBlockProfilerTester::expect(m, arraysize!(expected), &raw mut expected as *mut u32);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicBlockProfilerTestProfileDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicBlockProfilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProfileDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrBasicBlockProfilerTestProfileDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicBlockProfilerTestProfileDiamondTest>>(TestFactoryImplVtable::<BasicBlockProfilerTestProfileDiamondTest>::new_basic_block_profiler_test_profile_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockProfilerTestProfileDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BASIC_BLOCK_PROFILER_TEST_PROFILE_DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTestProfileDiamondTestVtable {
    pub destroy: unsafe fn(*mut BasicBlockProfilerTestProfileDiamondTest),
    pub delete: unsafe fn(*mut BasicBlockProfilerTestProfileDiamondTest),
    pub set_up: unsafe fn(*mut BasicBlockProfilerTestProfileDiamondTest),
    pub tear_down: unsafe fn(*mut BasicBlockProfilerTestProfileDiamondTest),
    pub test_body: unsafe fn(*mut BasicBlockProfilerTestProfileDiamondTest),
    pub setup: unsafe fn(*mut BasicBlockProfilerTestProfileDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_BLOCK_PROFILER_TEST_PROFILE_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicBlockProfilerTestProfileDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockProfilerTestProfileDiamondTestVtable {
        destroy: BasicBlockProfilerTestProfileDiamondTest::destroy,
        delete: |p0| unsafe {
            BasicBlockProfilerTestProfileDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicBlockProfilerTestProfileDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTestProfileLoopTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BasicBlockProfilerTestProfileLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = BasicBlockProfilerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        rt::scoped!(RawMachineLabel, header = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, body = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, end = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        let one = RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 1);
        RawMachineAssembler::goto(&raw mut (*m).base.base_raw_machine_assembler, &raw mut header);
        RawMachineAssembler::bind(&raw mut (*m).base.base_raw_machine_assembler, &raw mut header);
        let count = RawMachineAssembler::phi(
            &raw mut (*m).base.base_raw_machine_assembler,
            MachineRepresentation::Word32,
            RawMachineAssembler::parameter(&raw mut (*m).base.base_raw_machine_assembler, 0),
            one,
        );
        RawMachineAssembler::branch(
            &raw mut (*m).base.base_raw_machine_assembler,
            count,
            &raw mut body,
            &raw mut end,
            BranchHint::None,
        );
        RawMachineAssembler::bind(&raw mut (*m).base.base_raw_machine_assembler, &raw mut body);
        Node::replace_input(
            count,
            1,
            RawMachineAssembler::int32_sub(&raw mut (*m).base.base_raw_machine_assembler, count, one),
        );
        RawMachineAssembler::goto(&raw mut (*m).base.base_raw_machine_assembler, &raw mut header);
        RawMachineAssembler::bind(&raw mut (*m).base.base_raw_machine_assembler, &raw mut end);
        RawMachineAssembler::return_(&raw mut (*m).base.base_raw_machine_assembler, one);
        RawMachineAssemblerTesterVtable::<i32>::generate_code(m as *mut RawMachineAssemblerTesterVtable<i32>);
        {
            let mut expected: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
            BasicBlockProfilerTester::expect(m, arraysize!(expected), &raw mut expected as *mut u32);
        }
        let mut runs: [u32; 4] = [0, 1, 500, 10000];
        let mut i: usize = 0;
        while i < arraysize!(runs) {
            {
                BasicBlockProfilerTester::reset_counts(m);
                check_eq!(
                    1,
                    CallHelper::<i32>::call_4(m as *mut CallHelper<i32>, *(&raw mut runs as *mut u32).add(i) as i32),
                    c"1 == m.Call(static_cast<int>(runs[i]))"
                );
                let mut expected: [u32; 7] = [
                    1,
                    (*(&raw mut runs as *mut u32).add(i)).wrapping_add(1),
                    *(&raw mut runs as *mut u32).add(i),
                    *(&raw mut runs as *mut u32).add(i),
                    1,
                    1,
                    0,
                ];
                BasicBlockProfilerTester::expect(m, rt::len(&raw const expected), &raw mut expected as *mut u32);
            }
            i += 1;
        }
    }
}

pub static BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_basic_block_profiler_test_profile_loop_test_test_info() {
    *BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBasicBlockProfilerTestProfileLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BasicBlockProfilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProfileLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrBasicBlockProfilerTestProfileLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BasicBlockProfilerTestProfileLoopTest>>(TestFactoryImplVtable::<BasicBlockProfilerTestProfileLoopTest>::new_basic_block_profiler_test_profile_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockProfilerTestProfileLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTestProfileLoopTestVtable {
    pub destroy: unsafe fn(*mut BasicBlockProfilerTestProfileLoopTest),
    pub delete: unsafe fn(*mut BasicBlockProfilerTestProfileLoopTest),
    pub set_up: unsafe fn(*mut BasicBlockProfilerTestProfileLoopTest),
    pub tear_down: unsafe fn(*mut BasicBlockProfilerTestProfileLoopTest),
    pub test_body: unsafe fn(*mut BasicBlockProfilerTestProfileLoopTest),
    pub setup: unsafe fn(*mut BasicBlockProfilerTestProfileLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<BasicBlockProfilerTestProfileLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockProfilerTestProfileLoopTestVtable {
        destroy: BasicBlockProfilerTestProfileLoopTest::destroy,
        delete: |p0| unsafe {
            BasicBlockProfilerTestProfileLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BasicBlockProfilerTestProfileLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
