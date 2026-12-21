// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/basic-block-profiler-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBasicBlockProfilerTestProfileDiamondTest, UniquePtrBasicBlockProfilerTestProfileLoopTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, check_ne};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::raw_machine_assembler::{RawMachineLabel, RawMachineLabelType};
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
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
pub struct BasicBlockProfilerTester {
    pub base: RawMachineAssemblerTester<i32>,
    pub flag_scope: FlagScope<bool>,
}

rt::derives!(BasicBlockProfilerTester, base: RawMachineAssemblerTester<i32>);

impl BasicBlockProfilerTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BASIC_BLOCK_PROFILER_TESTER_VTABLE));
        self.flag_scope.destroy();
        RawMachineAssemblerTester::<i32>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        RawMachineAssemblerTester::<i32>::construct_with_arg(self, isolate, zone, MachineType::Int32());
        self.m().vptr = Ptr::new(rt::table!(BASIC_BLOCK_PROFILER_TESTER_VTABLE));
        self.flag_scope.construct(V8_FLAGS.p().turbo_profiling.p(), true);
    }

    #[inline]
    pub unsafe fn reset_counts(&self) {
        BasicBlockProfiler::get().reset_counts(self.base_raw_machine_assembler.isolate());
    }

    #[inline]
    pub unsafe fn expect(&self, size: usize, expected: Ptr<u32>) {
        let l = BasicBlockProfiler::get().data_list();
        check_ne!(0, l.size() as i32, c"0 != static_cast<int>(l->size())");
        let data = l.back().get();
        check_eq!(size as i32, data.n_blocks() as i32, c"static_cast<int>(size) == static_cast<int>(data->n_blocks())");
        let counts = data.counts();
        for i in 0..size {
            check_eq!(*expected.add(i), *counts.add(i), c"expected[i] == counts[i]");
        }
    }

    #[inline]
    pub unsafe fn set_counts(&self, size: usize, new_counts: Ptr<u32>) {
        let l = BasicBlockProfiler::get().data_list();
        check_ne!(0, l.size() as i32, c"0 != static_cast<int>(l->size())");
        let data = l.back().get();
        check_eq!(size as i32, data.n_blocks() as i32, c"static_cast<int>(size) == static_cast<int>(data->n_blocks())");
        let counts = data.counts();
        for i in 0..size {
            *counts.add(i).m() = *new_counts.add(i);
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
    unsafe fn destroy(this: *mut BasicBlockProfilerTester) { BasicBlockProfilerTester::destroy(&*this) }
}

pub static BASIC_BLOCK_PROFILER_TESTER_VTABLE: rt::Const<(rt::VTable<BasicBlockProfilerTesterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BasicBlockProfilerTesterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            generate: |p0| unsafe { Ptr::new(p0 as *mut RawMachineAssemblerTester<i32>).generate() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerTestProfileDiamondTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BasicBlockProfilerTestProfileDiamondTest, base: TestWithIsolateAndZone);

impl BasicBlockProfilerTestProfileDiamondTest {
    pub unsafe fn test_body(&self) {
        rt::object!(m = BasicBlockProfilerTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::scoped!(RawMachineLabel, blocka = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, blockb = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, end = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        m.base_raw_machine_assembler.branch(
            m.base_raw_machine_assembler.parameter(0),
            blocka.p(),
            blockb.p(),
            BranchHint::None,
        );
        m.base_raw_machine_assembler.bind(blocka.p());
        m.base_raw_machine_assembler.goto(end.p());
        m.base_raw_machine_assembler.bind(blockb.p());
        m.base_raw_machine_assembler.goto(end.p());
        m.base_raw_machine_assembler.bind(end.p());
        m.base_raw_machine_assembler.return_(m.base_raw_machine_assembler.int32_constant(0));
        m.generate_code();
        {
            let mut expected: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
            m.expect(arraysize!(expected), expected.p().cast());
        }
        m.call_with_arg(0);
        {
            let mut expected: [u32; 7] = [1, 1, 1, 0, 0, 1, 0];
            m.expect(arraysize!(expected), expected.p().cast());
        }
        m.reset_counts();
        m.call_with_arg(1);
        {
            let mut expected: [u32; 7] = [1, 0, 0, 1, 1, 1, 0];
            m.expect(arraysize!(expected), expected.p().cast());
        }
        m.call_with_arg(0);
        {
            let mut expected: [u32; 7] = [2, 1, 1, 1, 1, 2, 0];
            m.expect(arraysize!(expected), expected.p().cast());
        }
        // Set the counters very high, to verify that they saturate rather than
        // overflowing.
        let mut near_overflow: [u32; 7] =
            [u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, u32::MAX - 1, 0];
        m.set_counts(arraysize!(near_overflow), near_overflow.p().cast());
        m.expect(arraysize!(near_overflow), near_overflow.p().cast());
        m.call_with_arg(0);
        m.call_with_arg(0);
        let mut expected: [u32; 7] = [u32::MAX, u32::MAX, u32::MAX, u32::MAX - 1, u32::MAX - 1, u32::MAX, 0];
        m.expect(arraysize!(expected), expected.p().cast());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BasicBlockProfilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProfileDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".p(), 57), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBasicBlockProfilerTestProfileDiamondTest>(TestFactoryImpl::<BasicBlockProfilerTestProfileDiamondTest>::new_basic_block_profiler_test_profile_diamond_test())).0).release().cast())
    };
}

impl BasicBlockProfilerTestProfileDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BASIC_BLOCK_PROFILER_TEST_PROFILE_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BasicBlockProfilerTestProfileDiamondTestVtable {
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
pub struct BasicBlockProfilerTestProfileLoopTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BasicBlockProfilerTestProfileLoopTest, base: TestWithIsolateAndZone);

impl BasicBlockProfilerTestProfileLoopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(m = BasicBlockProfilerTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::scoped!(RawMachineLabel, header = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, body = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        rt::scoped!(RawMachineLabel, end = RawMachineLabel::new(RawMachineLabelType::NonDeferred));
        let one = m.base_raw_machine_assembler.int32_constant(1);
        m.base_raw_machine_assembler.goto(header.p());
        m.base_raw_machine_assembler.bind(header.p());
        let count = m.base_raw_machine_assembler.phi(
            MachineRepresentation::Word32,
            m.base_raw_machine_assembler.parameter(0),
            one,
        );
        m.base_raw_machine_assembler.branch(count, body.p(), end.p(), BranchHint::None);
        m.base_raw_machine_assembler.bind(body.p());
        count.replace_input(1, m.base_raw_machine_assembler.int32_sub(count, one));
        m.base_raw_machine_assembler.goto(header.p());
        m.base_raw_machine_assembler.bind(end.p());
        m.base_raw_machine_assembler.return_(one);
        m.generate_code();
        {
            let mut expected: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
            m.expect(arraysize!(expected), expected.p().cast());
        }
        let mut runs: [u32; 4] = [0, 1, 500, 10000];
        let mut i: usize = 0;
        while i < arraysize!(runs) {
            {
                m.reset_counts();
                check_eq!(
                    1,
                    m.call_with_arg(*runs.p().cast::<u32>().add(i) as i32),
                    c"1 == m.Call(static_cast<int>(runs[i]))"
                );
                let mut expected: [u32; 7] = [
                    1,
                    (*runs.p().cast::<u32>().add(i)).wrapping_add(1),
                    *runs.p().cast::<u32>().add(i),
                    *runs.p().cast::<u32>().add(i),
                    1,
                    1,
                    0,
                ];
                m.expect(arraysize!(expected), expected.p().cast());
            }
            i += 1;
        }
    }
}

pub static BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_basic_block_profiler_test_profile_loop_test_test_info() {
    *BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BasicBlockProfilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProfileLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".p(), 117), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/basic-block-profiler-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBasicBlockProfilerTestProfileLoopTest>(TestFactoryImpl::<BasicBlockProfilerTestProfileLoopTest>::new_basic_block_profiler_test_profile_loop_test())).0).release().cast())
    };
}

impl BasicBlockProfilerTestProfileLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BASIC_BLOCK_PROFILER_TEST_PROFILE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: BasicBlockProfilerTestProfileLoopTestVtable {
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
